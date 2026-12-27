use crate::BodyDocument;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Posture {
    Upright,
    Bent,
    Reaching,
    Low,
    Curled,
    Fallen,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Figure {
    pub outlines: Vec<[[f32; 2]; 6]>,
}

impl Figure {
    pub fn of(body: &BodyDocument, posture: Posture) -> Self {
        let bounds = body.aabb();
        let centre = [0, 1, 2].map(|k| (bounds.min[k] as f32 + bounds.max[k] as f32) * 0.5);
        let extent = bounds.extent().map(|n| n as f32);
        let span = extent[0] + extent[2];
        let scale = span.max(0.5 * span + extent[1]).max(1.0).recip();
        let project = |[x, y, z]: [f32; 3]| {
            let (u, v) = ((x - z) * scale, ((x + z) * 0.5 - y) * scale);
            match posture {
                Posture::Upright => [u, v],
                Posture::Bent => [u - v * 0.4, v * 0.72 + u * 0.3],
                Posture::Reaching => [1.1 * u - v * 0.24, 0.92 * v],
                Posture::Low => [u, v * 0.65],
                Posture::Curled => [u * 0.74, v * 0.46],
                Posture::Fallen => [v, -u * 0.46],
            }
        };
        let outlines = body.living().filter_map(|part| {
            let pivot = body.world_pivot(part.id)?;
            let corners = [[-1,1,1], [-1,1,-1], [1,1,-1], [1,-1,-1], [1,-1,1], [-1,-1,1]];
            Some(corners.map(|direction: [i32; 3]| project([0, 1, 2].map(|k| {
                pivot[k] as f32 - centre[k] + part.half_extent[k] as f32 * direction[k] as f32
            }))))
        }).collect();
        Self { outlines }
    }

    pub fn group(count: u64) -> impl Iterator<Item = [f32; 2]> {
        let count = count.min(8);
        let width = count.min(3).max(1);
        (0..count).map(move |n| {
            let row = n / width;
            let across = width.min(count - row * width);
            let x = (n % width) as f32 - 0.5 * (across - 1) as f32;
            let y = row as f32 - 0.5 * ((count - 1) / width) as f32;
            [x * 1.12, y]
        })
    }
}

#[test]
fn the_same_body_can_be_read_at_rest_and_feeding_in_a_group() {
    let body = BodyDocument::new(crate::VolumeRef::from_tag(1), [2, 3, 4]);
    let rest = Figure::of(&body, Posture::Low);
    assert_eq!(rest.outlines.len(), 1);
    assert_ne!(rest, Figure::of(&body, Posture::Bent));
    for n in 0..=9 {
        let at: Vec<_> = Figure::group(n).collect();
        assert_eq!(at.len(), n.min(8) as usize);
        assert!(at.iter().enumerate().all(|(i, p)| !at[..i].contains(p)));
    }
}
