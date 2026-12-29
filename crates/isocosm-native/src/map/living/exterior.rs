// SPDX-License-Identifier: MPL-2.0
//! Build the shell on the authority side. A closed cavity is not an exterior.
use cosmograph::{schema::Entity,simulation::Simulation};
use isocosm_core::table_map::Exterior;
use isometer_core::form::{self,MATERIAL_BODY};
use std::collections::VecDeque;

const GRAIN:i32=3;
const NEIGHBOURS:[[i32;3];6]=[[1,0,0],[-1,0,0],[0,1,0],[0,-1,0],[0,0,1],[0,0,-1]];

pub(super) fn project(sim:&Simulation,life:&Entity)->Option<Exterior>{
    let doc=life.body.as_ref()?;
    let bounds=doc.aabb();
    let shape=[0,1,2].map(|i|(bounds.max[i]-bounds.min[i])*GRAIN);
    let size=shape.map(|v|v as u32);
    let [w,h,d]=size.map(|n|n as usize);
    let count=w.checked_mul(h)?.checked_mul(d)?;
    if count==0 || count>8*1024*1024 {return None}
    let mut cells=vec![0;count];
    for part in doc.living() {
        let Some(mut sample)=sim.part_form(life,part.id) else{continue};
        let at=doc.world_pivot(part.id)?;
        let yaw=doc.world_yaw(part.id)?;
        if sample.half.contains(&0){continue}
        sample.half=sample.half.map(|h|h*GRAIN);
        for (xyz,slot,_) in form::solid(&sample.express(),sample.half) {
            // Rotate centres, not corners: a negative axis subtracts one cell.
            let twice=yaw.rotate([0,1,2].map(|i|2*(xyz[i] as i32-part.pivot[i]*GRAIN)+1));
            let p=[0,1,2].map(|i|(at[i]-bounds.min[i])*GRAIN+twice[i].div_euclid(2));
            if (0..3).all(|k| (0..shape[k]).contains(&p[k])){
                let [x,y,z]=p.map(|n|n as usize);
                cells[(z*h+y)*w+x]=slot.saturating_sub(MATERIAL_BODY)+1;
            }
        }
    }
    let appearance=sim.skin_parts(life);
    let pattern=appearance.first().map_or(0,|s|s.pattern_seed as u32);
    let pigment=appearance.first().map_or(0,|s|s.color_seed);
    let base=[0,1,2].map(|i|100+((pigment>>(8*i))&95) as u8);
    let scale=|n:u16|base.map(|b|(u16::from(b)*n/100).min(255) as u8);
    let palette=vec![[0;3],base,scale(88),scale(114),[24,21,16],scale(68),scale(130)];
    let runs=exposed(size,&cells);
    (!runs.is_empty()).then_some(Exterior{size,runs,palette,pattern})
}

fn exposed(size:[u32;3],cells:&[u8])->Vec<[u32;5]> {
    let [w,h,d]=size.map(|v|v as i32);
    let id=|[x,y,z]:[i32;3]|((z*h+y)*w+x) as usize;
    let mut seen=vec![false;cells.len()];
    let mut air=VecDeque::new();
    let mut touch=|p:[i32;3],air:&mut VecDeque<_>|{
        let i=id(p);
        if !std::mem::replace(&mut seen[i],true) && cells[i]==0 {air.push_back(p)}
    };
    for z in 0..d {for y in 0..h {for x in 0..w {
        if x==0||y==0||z==0||x==w-1||y==h-1||z==d-1{touch([x,y,z],&mut air);}
    }}}
    while let Some(p)=air.pop_front(){
        for step in NEIGHBOURS {
            let q=[0,1,2].map(|i|p[i]+step[i]);
            if (0..3).all(|i|(0..size[i] as i32).contains(&q[i])){touch(q,&mut air);}
        }
    }
    let mut runs=Vec::new();
    for z in 0..d {for y in 0..h {
        let mut x=0;
        while x<w {
            let start=x;
            let i=id([x,y,z]);
            x+=1;
            if !seen[i]||cells[i]==0{continue}
            while x<w&&seen[id([x,y,z])]&&cells[id([x,y,z])]==cells[i]{x+=1;}
            runs.push([start as u32,y as u32,z as u32,(x-start) as u32,cells[i].into()]);
        }
    }}
    runs
}

#[test]
fn hidden_material_and_enclosed_void_do_not_change_a_sighting(){
    let mut solid=vec![1u8;125];
    let before=exposed([5;3],&solid);
    solid[62]=5;
    assert_eq!(before,exposed([5;3],&solid));
    solid[61]=0;
    assert_eq!(before,exposed([5;3],&solid));
    solid[60]=0;
    assert!(exposed([5;3],&solid).iter().any(|r|r[4]==5));
}
