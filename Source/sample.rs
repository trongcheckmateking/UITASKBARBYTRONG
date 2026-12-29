use smooth_core::{rect,flight::{Path,Effect::*}};
fn main(){
    let w=rect(28.,64.,800.,520.);
    let d=rect(632.,794.,52.,52.);
    for e in [Open,Minimize,Restore,Close]{
        let p=Path::new(e,w,d,None).unwrap();
        let (a,b)=(p.from,p.to);
        println!("{:?} {}",e,e.milliseconds());
        for i in 0..=20 {
            let s=p.sample(i as f32/20.);
            let r=s.area;
            println!("{} {} {} {} {}",(r.cx()-a.cx())/(b.cx()-a.cx()),(r.cy()-a.cy())/(b.cy()-a.cy()),(r.w-a.w)/(b.w-a.w),(r.h-a.h)/(b.h-a.h),s.opacity);
        }
    }
}
