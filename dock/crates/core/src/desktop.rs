// Lưu Ly Desktop 3.0 · modified 2026-12-29. See LUULY.md.
//! Pure launcher state. Store group membership by application id, never by screen position.
use std::collections::BTreeMap;
pub const GROUPS: [&str; 6] = ["Công việc", "Học tập", "Sáng tạo", "Giải trí", "Liên lạc", "Công cụ"];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page { Start, Search, Overview, Widgets }
#[derive(Debug, PartialEq, Eq)]
pub enum Tile<'a> { App(&'a str), Group(u8, Vec<&'a str>) }

pub fn tiles<'a>(pins:&'a [String], map:&BTreeMap<String,u8>, inside:Option<u8>)->Vec<Tile<'a>>{
    let mut out=Vec::with_capacity(pins.len());
    let mut indices:[Option<usize>;6]=[None;6];
    for id in pins {
        let key=map.get(id).copied().filter(|g| (*g as usize)<GROUPS.len());
        if let Some(g)=inside {
            if key==Some(g){out.push(Tile::App(id));}
        }else if let Some(g)=key {
            let idx=indices[g as usize].get_or_insert_with(||{
                out.push(Tile::Group(g,Vec::new()));out.len()-1
            });
            if let Tile::Group(_,members)=&mut out[*idx]{members.push(id);}
        }else{out.push(Tile::App(id));}
    }
    out
}
pub fn assign(pins:&mut Vec<String>,map:&mut BTreeMap<String,u8>,id:String,group:Option<u8>){
    if let Some(g)=group.filter(|g| (*g as usize)<GROUPS.len()){
        if !pins.contains(&id){pins.push(id.clone());}
        map.insert(id,g);
    } else {map.remove(&id);}
}
pub fn align_offset(width:f32,margin:f32,left:f32,right:f32,align:u8)->f32{
    if right-left>width-margin*2.0{return 0.0;}
    match align {1=>margin-left,2=>width-margin-right,_=>0.0}
}
pub fn tools(bar:&crate::config::Bar,width:f32)->[bool;4]{
    let [a,b,c]=bar.tools(width);
    [a,b,c,bar.windows_buttons && bar.show_downloads && width>=800.0 &&
     (width>=1160.0 || (a as usize+b as usize+c as usize)<if width<960.0{1}else if width<1100.0{2}else{3})]
}
