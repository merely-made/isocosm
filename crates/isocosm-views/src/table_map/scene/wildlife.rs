// SPDX-License-Identifier: MPL-2.0
use super::*;

pub(super) struct Animal {
    pub(super) subject:SubjectKey,
    pub(super) palette:Vec<[u8;3]>,
    pub(super) pattern:u32,
    document:BodyDocument,
    at:[f32;3],
}

impl Animal {
    pub(super) fn body(&self)->SceneBody<'_> {
        SceneBody {
            subject:self.subject,document:&self.document,
            pose:Pose{position:self.at,yaw_radians:0.},
            scale:1./isometer::SKIN_GRAIN as f32,grounded:true,tint:[1.;3],
            materials:&[],always_visible:false,damage:&[],
        }
    }
}

impl Pass {
    pub(super) fn stand_wildlife(&mut self) {
        self.wildlife.clear();
        for (i,life) in self.shown.map.wildlife.iter().enumerate() {
            if life.site!=self.shown.map.site||!self.shown.within(life.at)||!self.shown.seen(life.at){continue;}
            let Some(shell)=&life.exterior else{continue};
            let [w,h,d]=shell.size;
            if shell.size.contains(&0)||w.checked_mul(h).and_then(|n|n.checked_mul(d)).is_none_or(|n|n>8*1024*1024)
                || shell.palette.len()>256 || shell.runs.iter().any(|&[x,y,z,n,m]|{
                    y>=h||z>=d||x>=w||n>w-x||m as usize>=shell.palette.len()
                }){continue}
            let mut volume=Volume::empty(shell.size);
            for &[x,y,z,n,m] in &shell.runs {
                for dx in 0..n {volume.set(x+dx,y,z,m as u8);}
            }
            let reference=volume.content_ref();
            self.tokens.volumes.insert(reference,volume);
            let pivot=shell.size.map(|n|n.div_ceil(2) as i32);
            let mut at=self.shown.local(life.at).map(|v|v as f32);
            at[0]+=0.5;
            at[2]+=0.5;
            self.wildlife.push(Animal{
                subject:SubjectKey((1<<48)+i as u64),palette:shell.palette.clone(),
                pattern:shell.pattern,document:BodyDocument::new(reference,pivot),at,
            });
        }
    }
}
