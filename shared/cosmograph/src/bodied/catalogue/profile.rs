// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) fn kinds(kinds:&mut BTreeMap<Key, Template>){
    // A sensor is living sense tissue, rather than an eye painted on the face.
    for (name,shape,half_extent,cell) in [
        ("eye","",[1,1,1],"sense"),
        ("snout","snout",[2,2,3],"intake"),
        ("jaw","jaw",[2,1,3],"contract"),
        ("ear","ear",[1,2,1],"sense"),
        ("crest","crest",[1,2,3],""),
        ("horn","horn",[1,3,1],""),
        ("fin","fin",[1,3,2],"contract"),
        ("wing","wing",[4,1,3],"contract"),
        ("pincer","pincer",[1,1,3],"contract"),
        ("upper","",[1,2,1],"contract"),
        ("lower","",[1,2,1],"contract"),
        ("foot","",[1,1,2],"contract"),
    ] {
        let cells=if cell.is_empty(){BTreeMap::new()}else{
            BTreeMap::from([(format!("function:{cell}"),crate::anatomy::capacity(half_extent))])
        };
        let shape=crate::anatomy::declared_shape(shape).unwrap_or_default().into();
        kinds.insert(format!("kind:founder-{name}"),Template{half_extent,cells,shape,port:None});
    }
}

pub(super) fn articulate(grammar:&mut Grammar,profile:u64){
    use ChainFacing::{Outward,Below,Front};
    let leg=&mut grammar.seed[1];
    leg.facing=Facing::Back;
    leg.per_segment=1;
    leg.bears=Some("kind:founder-upper".into());
    leg.chain=[("upper",Outward),("lower",Below),("foot",Front)].into_iter().map(|(name,facing)|ChainLink{
        kind:format!("kind:founder-{name}"),facing,distal:true,
    }).collect();
    let head=grammar.seed.len() as u8;
    let mut add=|parent:u8,part:&str,facing:Facing,borne:Option<(&str,Facing)>|{
        let mut run=super::super::bare(1,&format!("founder-{part}"));
        run.parent=Some(parent);
        run.facing=facing;
        if let Some((part,socket))=borne{
            run.bears=Some(format!("kind:founder-{part}"));
            run.per_segment=1;
            run.socket=socket;
        }
        grammar.seed.push(run);
    };
    add(0,"snout",Facing::Front,Some(("eye",Facing::Right)));
    add(head,"jaw",Facing::Below,None);
    let feature=["ear","horn","crest","fin","wing","pincer"][profile as usize%6];
    add(head,feature,Facing::Above,None);
}
