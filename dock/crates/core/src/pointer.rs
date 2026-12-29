// Lưu Ly 2.2 • 2026-12-29. Shared by the Windows shell and input replay tests.
use crate::config::Bar;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action { Volume, Group }

#[derive(Default)]
pub struct Gesture {
    target: Option<(isize, String, Action)>,
    last_ms: u64,
    horizontal: bool,
    carry: i32,
    fired: bool,
    direction: i32,
    locked: bool,
    blocked_until: u64,
}

impl Gesture {
    pub fn reset(&mut self) { *self=Self::default(); }

    /// Leave the button without transferring any partial detent. Retain the
    /// refractory interval of a completed swipe, even over the gap between icons.
    pub fn leave(&mut self) {
        self.carry=0;
        if !self.locked { self.reset(); }
    }

    /// A diagonal touchpad swipe can arrive as alternating wheel messages.
    /// A disabled axis is irrelevant, not the beginning of a new gesture.
    pub fn app(&mut self, bar:&Bar, ms:u64, screen:isize, id:&str, horizontal:bool, delta:i32)->i32 {
        if !(if horizontal {bar.horizontal_apps} else {bar.scroll_apps}) { return 0; }
        self.feed(ms, screen, id, Action::Group, horizontal,
            if horizontal {delta} else {delta.saturating_neg()}, bar.touchpad)
    }
    pub fn speaker(&mut self, bar:&Bar, ms:u64, screen:isize, ctrl:bool, horizontal:bool, delta:i32)->i32 {
        if !bar.can_adjust(ctrl) { self.leave(); return 0; }
        if horizontal { return 0; }
        self.feed(ms,screen,"",Action::Volume,false,delta,bar.touchpad)
    }
    pub fn feed(&mut self, ms:u64, screen:isize, id:&str, action:Action, horizontal:bool, delta:i32, pad:bool)->i32 {
        if delta==0 {return 0;}
        let idle = ms < self.last_ms || ms-self.last_ms > if pad {235} else {180};
        self.last_ms=ms;
        if !idle && self.locked {return 0;}

        let same=self.target.as_ref().is_some_and(|t| t.0==screen && t.1==id && t.2==action);
        let d=delta.clamp(-480,480);
        if !same || idle {
            if !same {self.target=Some((screen,id.to_owned(),action));}
            self.carry=0;
            self.fired=false;
            self.horizontal=horizontal;
            self.blocked_until=0;
            self.direction=0;
            self.locked=false;
        } else if self.horizontal!=horizontal {
            if self.fired || self.carry.abs() >= 48 || self.carry.abs()>=d.abs() {return 0;}
            self.carry=0;
            self.horizontal=horizontal;
        }

        let quantum=if pad && action==Action::Volume {180} else {120};
        let reverse=self.direction!=0 && d.signum()!=self.direction;
        // A full opposite notch may correct an overshoot immediately.
        if ms<self.blocked_until && !(reverse && d.abs()>=quantum) {return 0;}
        if self.carry.signum()!=d.signum() {
            // Subtract low-amplitude touchpad jitter from the accumulated
            // distance. A clear reversal starts from zero.
            if pad && d.abs()<=4 && self.carry.abs()>d.abs() {
                self.carry+=d;
                return 0;
            }
            self.carry=0;
        }
        self.carry+=d;
        let n=self.carry/quantum;
        if n==0 {return 0;}
        self.carry%=quantum;
        self.fired=true;
        self.direction=n.signum();
        match action {
            Action::Group => {
                self.locked=pad||horizontal;
                self.blocked_until=ms.saturating_add(65);
                n.signum()
            }
            Action::Volume if pad => {
                self.blocked_until=ms.saturating_add(65);
                n.signum()
            }
            Action::Volume => 2*n.clamp(-3,3),
        }
    }
}
/// The offscreen Windows runner and the cross-platform unit tests share this replay.
pub fn replay_ok()->bool {
    for pad in [false,true] {
        let mut g=Gesture::default();
        let mut bar=Bar::default();
        bar.touchpad=pad;
        let total:i32=(0..45).map(|i|g.app(&bar,i*10,1,"demo",true,25)).sum();
        if total!=1 || g.app(&bar,800,1,"demo",true,-120)!=-1 {return false;}
        if next_window(&[1,2,3],1,-1)!=Some(3) {return false;}
        if g.speaker(&bar,910,1,false,false,180)!=0 {return false;}
        if g.speaker(&bar,1210,1,false,false,180)!=if pad {1}else{2} {return false;}
    }
    true
}
pub fn next_window(group:&[isize],active:isize,direction:i32)->Option<isize>{
    if group.len()<2 || direction==0{return None;}
    match group.iter().position(|&w|w==active) {
        Some(i) => Some(group[if direction>0{(i+1)%group.len()}else{(i+group.len()-1)%group.len()}]),
        None=>group.first().copied(),
    }
}
impl Bar {
    pub fn tools(&self,w:f32)->[bool;3]{
        let mut limit=if !self.windows_buttons || w<800.0{0}else if w<960.0{1}else if w<1100.0{2}else{3};
        [self.show_search,self.show_tasks,self.show_widgets].map(|enabled|{
            if !enabled||limit==0{return false} limit-=1;true
        })
    }
    pub fn has_status(&self)->bool{
        self.show_date||self.show_time||self.show_sound||self.show_network||self.show_battery||
        self.windows_status&&(self.show_bell||self.show_language||self.show_tray)
    }
    pub fn can_adjust(&self,ctrl:bool)->bool{self.show_sound && self.wheel_volume && (!self.wheel_guard||ctrl)}
    pub fn drag_ready(&self,dx:f32,dy:f32,limit:f32)->bool{
        self.reorder && dx.abs()>limit*if self.touchpad{1.65}else{1.0} && dx.abs()>=dy.abs()
    }
    /// Reject a click after a failed drag, even if the pointer comes back.
    pub fn cancel_app_press(&self,dx:f32,dy:f32)->bool {
        let limit=if self.touchpad {14.0} else {10.0};
        dx.abs().max(dy.abs())>=limit && (!self.reorder || dy.abs()>dx.abs())
    }
    pub fn hover_delay(&self,calling:bool)->u64{
        if calling{800}else if self.slow_hover{660}else if self.touchpad{455}else{310}
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test] fn fine_wheel_deltas(){
        for divisor in [1,2,3,4,5,6,8,10,12,15,20,24,30,40,60,120]{
            for sign in [-1,1]{
                let mut g=Gesture::default();
                let sum:i32=(0..divisor).map(|i|g.feed(i as u64,1,"",Action::Volume,false,sign*120/divisor,false)).sum();
                assert_eq!(sum,2*sign);
            }
        }
    }
    #[test] fn pad_inertia_and_rapid_reversal(){
        let mut g=Gesture::default();
        for i in 0..100{assert_eq!(g.feed(i*9,1,"x",Action::Group,true,30,true),if i==3{1}else{0})}
        assert_eq!(g.feed(1200,1,"x",Action::Group,true,-120,true),-1);
        assert_eq!(g.feed(1210,1,"x",Action::Group,false,-120,true),0);
    }
    #[test] fn no_leak_between_targets(){
        let mut g=Gesture::default();
        for (ms,screen,key,v) in [(0,0,"a",90),(8,1,"a",50),(15,1,"b",80),(28,1,"b",-50),(300,1,"b",-80)]{
            assert_eq!(g.feed(ms,screen,key,Action::Group,false,v,false),0)
        }
        assert_eq!(g.feed(310,1,"b",Action::Group,false,-40,false),-1);
        g.reset();assert_eq!(g.feed(320,1,"b",Action::Group,false,120,false),1);
    }
    #[test] fn smooth_low_speed_volume_and_bounds(){
        let mut g=Gesture::default();let mut total=0;
        for i in 0..100{total+=g.feed(i*10,1,"",Action::Volume,false,30,true);}
        assert!((1..=16).contains(&total));
        assert_eq!(g.feed(1500,1,"",Action::Volume,false,i32::MAX,false),6);
        assert_eq!(g.feed(1510,1,"",Action::Volume,false,i32::MIN,false),-6);
    }
    #[test] fn group_wraps_without_launch_or_minimize(){
        let ids=[10,15,20];
        for (a,d,w) in [(10,1,15),(20,1,10),(10,-1,20),(0,-1,10)]{assert_eq!(next_window(&ids,a,d),Some(w))}
        assert_eq!(next_window(&[10],10,1),None);assert_eq!(next_window(&[],0,1),None);
    }
    #[test] fn all_shortcut_masks_at_every_breakpoint(){
        for i in 0..16 {
            let mut b=Bar::default();
            b.windows_buttons=i&8!=0;b.show_search=i&1!=0;b.show_tasks=i&2!=0;b.show_widgets=i&4!=0;
            for (w,cap) in [(640.,0),(799.,0),(800.,1),(959.,1),(960.,2),(1099.,2),(1100.,3),(1920.,3)]{
                let visible=b.tools(w);
                let allowed=[b.show_search,b.show_tasks,b.show_widgets];
                for k in 0..3{assert!(!visible[k]||allowed[k]);}
                assert_eq!(visible.into_iter().filter(|x|*x).count(),if b.windows_buttons{allowed.into_iter().filter(|x|*x).count().min(cap)}else{0});
            }
        }
    }
    #[test] fn diagonal_drag_and_hover(){
        let mut b=Bar::default();
        assert!(!b.drag_ready(6.,8.,5.));assert!(b.drag_ready(-7.,0.,5.));
        b.touchpad=true;assert!(!b.drag_ready(7.,0.,5.));assert!(b.drag_ready(10.,3.,5.));
        b.reorder=false;assert!(!b.drag_ready(88.,0.,5.));
        assert_eq!(b.hover_delay(false),455);b.slow_hover=true;assert_eq!(b.hover_delay(false),660);assert_eq!(b.hover_delay(true),800);
    }
    #[test] fn guards_and_status(){
        let mut b=Bar::default();
        for i in 0..16{
            b.show_sound=i&1!=0;b.wheel_guard=i&2!=0;b.wheel_volume=i&4!=0;
            assert_eq!(b.can_adjust(i&8!=0),i&5==5&&(i&2==0||i&8!=0));
        }
        b.show_sound=false;b.show_network=false;b.show_battery=false;b.show_time=false;b.show_date=false;b.windows_status=false;
        assert!(!b.has_status());b.show_date=true;assert!(b.has_status());
    }
}
