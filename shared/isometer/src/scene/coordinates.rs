use super::*;
use isometer_render::light::LightBlock;

pub(super) fn camera(c:SlabCamera, cell:f32) -> SlabCamera {
    use crate::camera::Cutaway;
    SlabCamera { centre:c.centre.map(|v| v/cell),half_height:c.half_height/cell,depth:c.depth/cell,
        cutaway:c.cutaway.map(|cut| match cut {
            Cutaway::Bounds {min,max} => Cutaway::Bounds {min:min.map(|v| v/cell),max:max.map(|v| v/cell)},
            Cutaway::Plane {normal,distance} => Cutaway::Plane {normal,distance:distance/cell},
        }),
        sightline:c.sightline.map(|s| isometer_lens::SightlineCut {
            target: s.target.map(|v| v/cell),
            radius: s.radius / cell,
        }),
        projection:match c.projection {
            crate::Projection::Perspective {vertical_fov,near} =>
                crate::Projection::Perspective {vertical_fov,near:near/cell},
            slab => slab,
        },..c }
}
pub(super) fn pose(p:&CritterPose,cell:f32) -> CritterPose {
    let mut out=p.clone();
    out.bounds_centre=out.bounds_centre.map(|v| v/cell); out.bounds_radius/=cell;
    for eye in &mut out.eyes { for v in eye { *v/=cell; } }
    for capsule in &mut out.capsules {
        capsule.a=capsule.a.map(|v| v/cell); capsule.b=capsule.b.map(|v| v/cell);
        capsule.ra/=cell; capsule.rb/=cell;
    }
    out
}
pub(super) fn appearance(a:Option<TerrainAppearance>,cell:f32) -> Option<TerrainAppearance> {
    a.map(|mut a| { a.section_centre=a.section_centre.map(|v| v/cell); a.clearing_y/=cell; a })
}
pub(super) fn light(block:&LightBlock,centre:[f32;3],cell:f32) -> LightBlock {
    let near=isometer_render::light::nearest(block,centre);
    isometer_render::light::local(&near,[0.0;3],cell,([f32::MIN;3],[f32::MAX;3]))
}
