// Lưu Ly Desktop 3.3 · 2026-12-29
//! One view for CPU, memory and network. The existing sampler runs on demand.
use super::bar::{load_color, percent, speed};
use crate::{state::*, ui::*};
use smooth_core::{desk, i18n::tr, rect};

pub fn draw(ui: &mut Ui) {
    let (st,c)=(ui.st,ui.c);
    let mut a=ui.p.area().inset(16.,14.);
    let mut head=a.cut_top(36.);
    ui.icon_button(head.cut_right(32.).center(30.,30.),g::CLOSE,tr("Close"),Act::Close);
    ui.p.icon(g::SPEED,head.cut_left(28.),18.,c.accent);
    ui.text(ll("Hiệu năng","Performance"),head,18.,600,c.text);
    let waiting=st.stats.mem_total==0;
    let footer=a.cut_bottom(42.).inset(0.,3.);
    ui.button(footer,Some(g::SPEED),tr("Task Manager"),Kind::Normal,Act::Url("taskmgr.exe".into()));
    a.cut_top(6.);
    let chart_h=if a.h<250. {66.} else {98.};
    for (i,mut r) in a.cut_top(chart_h).columns(2,10.).into_iter().enumerate(){
        ui.card(r);
        let mem=i==1;
        let (label,v,series)=if mem {
            ("RAM",desk::memory_fraction(st.stats.mem_used,st.stats.mem_total),&st.ram)
        }else{("CPU",st.stats.cpu,&st.cpu)};
        let col=load_color(&c,v);
        if st.by_memory==mem {ui.p.stroke(r.inset(0.6,0.6),14.,1.2,col);}
        let spot=ui.spot(r,label,14.,Act::RankMemory(mem));
        spot.tip=Some(if mem {format!("{} / {}",bytes(st.stats.mem_used),bytes(st.stats.mem_total))}else{ll("Xếp theo CPU","Sort by CPU").into()});
        r=r.inset(11.,7.);
        let mut row=r.cut_top(30.);
        ui.text(label,row.cut_left(44.),12.,600,c.dim);
        let value=if waiting || (!mem && series.len()<2) {"…".to_owned()}else{percent(v)};
        ui.right(&value,row,19.,600,c.text);
        if series.len()>1 {ui.p.chart(r.inset(0.,3.),&desk::history(series),1.8,col,true);}
    }
    let net = a.cut_top(41.);
    for (i,r) in net.columns(2,10.).into_iter().enumerate(){
        let (label,value)=if i==0{("↓",st.stats.down)}else{("↑",st.stats.up)};
        ui.center(&format!("{}  {}",label,speed(value)),r,12.5,600,if i==0{c.accent}else{c.good});
    }
    let mut label=a.cut_top(28.);
    let metric=if st.by_memory {"RAM"} else {"CPU"};
    ui.right(metric,label.cut_right(76.),12.,600,c.dim);
    ui.text(ll("Tiến trình dùng nhiều nhất","Top processes"),label,12.,600,c.dim);
    if st.top.is_empty(){
        ui.center(ll("Đang lấy mẫu…","Sampling…"),a,13.,400,c.dim);
        return;
    }
    let count=((a.h-2.)/32.).floor().clamp(0.,5.) as usize;
    for (i,p) in st.top.iter().take(count).enumerate(){
        let mut r=a.cut_top(32.);
        if i>0 {ui.p.fill(rect(r.x,r.y,r.w,1.),0.,c.line);}
        let v=if st.by_memory {bytes(p.memory)} else {percent(p.cpu)};
        ui.right(&v,r.cut_right(85.),13.,600,c.text);
        ui.text(&p.exe,r,13.,400,c.text);
    }
}
