use isometer_core::ground::{Ground, Terrain};

use crate::{
    BrickFrameInput, BrickMap, BrickRevision, FRAME_FORMAT, FarFacePass, Grade, PageTracer,
    Surface, TerrainAppearance, TerrainPalette, TraceCamera,
};

struct Basin;

impl Terrain for Basin {
    fn sea_level(&self, _: i32) -> i32 {
        1
    }
    fn surface(&self, _: i32, _: i32, _: i32) -> i32 {
        2
    }
}

#[test]
fn optical_water_transmits_riverbed_materials_and_absorbs_with_depth() {
    let Some(mut tracer) = crate::test_gpu::tracer(64, 64) else {
        eprintln!("no adapter; skipping optical water receipt");
        return;
    };
    let palette = TerrainPalette::new([
        [0.0, 0.0, 0.0],
        [0.04, 0.24, 0.30], // 1: water
        [0.72, 0.62, 0.22], // 2: bright sandy riverbed
        [0.10, 0.10, 0.12], // 3: dark basalt riverbed
    ])
    .with_surfaces(
        [0, 0, 0],
        [Surface::Plain, Surface::Water, Surface::Earth, Surface::Stone],
    );
    let appearance = TerrainAppearance {
        soil: [0.2; 3],
        rock: [0.2; 3],
        unknown: [0.2; 3],
        sky: [0.58, 0.72, 0.86],
        underground: [0.05; 3],
        section_centre: [0.0; 3],
        clearing_y: 0.0,
    };
    let camera = TraceCamera::orthographic_slab(
        [4.0, 14.0, 4.0],
        [0.0, -1.0, 0.0],
        [0.0, 0.0, -1.0],
        2.5,
        1.0,
        24.0,
    )
    .unwrap();
    let grade = Grade {
        fog_start: 1.0,
        ..Grade::clay()
    };

    let render_bed = |tracer: &mut crate::BrickTracer, rev: u64, bed_mat: u8, depth: i32| {
        let mut ground = Ground::grow_with(&Basin, 16, |_, _, _| bed_mat);
        for z in 0..8 {
            for x in 0..8 {
                for y in 3..(3 + depth) {
                    ground.write([([x, y, z], 1)]).unwrap();
                }
            }
        }
        let map = BrickMap::from_ground(&ground).unwrap();
        let input = BrickFrameInput::for_camera(&map, BrickRevision(rev), camera, &grade)
            .with_terrain_palette(&palette)
            .with_terrain_appearance(appearance);
        tracer.capture(input).unwrap().pixels
    };

    let shallow_sand = render_bed(&mut tracer, 1, 2, 1);
    let shallow_basalt = render_bed(&mut tracer, 2, 3, 1);
    let deep_sand = render_bed(&mut tracer, 3, 2, 5);

    assert_ne!(
        shallow_sand, shallow_basalt,
        "optical water must transmit distinct riverbed materials beneath the water surface"
    );
    let sum_red = |px: &[u8]| -> u64 { px.chunks_exact(4).map(|p| u64::from(p[0])).sum() };
    assert!(
        sum_red(&shallow_sand) > sum_red(&shallow_basalt),
        "bright sandy riverbed transmits more warm red light than dark basalt"
    );
    assert!(
        sum_red(&shallow_sand) > sum_red(&deep_sand),
        "Beer-Lambert depth absorption attenuates red light more strongly in deeper water"
    );
}

#[test]
fn page_tracer_and_far_face_pass_render_classed_bricks_and_subcell_relief() {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let Ok(adapter) = pollster::block_on(instance.request_adapter(&Default::default())) else {
        eprintln!("no adapter; skipping PageTracer / FarFacePass receipt");
        return;
    };
    let Ok((device, queue)) = pollster::block_on(adapter.request_device(&Default::default())) else {
        return;
    };

    let mut ground = Ground::grow_with(&Basin, 16, |_, _, _| 2);
    ground.write([([3, 3, 3], 1), ([4, 3, 3], 1)]).unwrap();
    let map = BrickMap::from_ground(&ground).unwrap();
    let palette = TerrainPalette::new([[0.0; 3], [0.42, 0.16, 0.10], [0.22, 0.34, 0.10]])
        .with_surfaces([0, 0, 0], [Surface::Plain, Surface::Brick, Surface::Meadow]);
    let camera = TraceCamera::perspective([3.5, 5.5, 7.5], [0.0, -0.45, -0.89], [0.0, 1.0, 0.0], 0.55, 1.0, 64.0)
        .unwrap();
    let clip = [
        [1.8, 0.0, 0.0, 0.0],
        [0.0, 1.8, 0.0, 0.0],
        [0.0, 0.0, -1.01, -1.0],
        [-6.3, -9.9, 7.3, 7.5],
    ];
    let grade = Grade {
        fog_start: 1.0,
        ..Grade::clay()
    };

    let make_tex = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("page test"),
            size: wgpu::Extent3d { width: 48, height: 48, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
    };
    let target = make_tex(
        FRAME_FORMAT,
        wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
    );
    let target_view = target.create_view(&Default::default());
    let depth = make_tex(
        wgpu::TextureFormat::Depth32Float,
        wgpu::TextureUsages::RENDER_ATTACHMENT,
    );
    let depth_view = depth.create_view(&Default::default());

    let mut far_faces = FarFacePass::with_format(device.clone(), queue.clone(), FRAME_FORMAT);
    let mut page_tracer = PageTracer::with_format(device.clone(), queue.clone(), FRAME_FORMAT);

    let mut encoder = device.create_command_encoder(&Default::default());
    drop(encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view: &target_view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(wgpu::Color::BLACK),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
            view: &depth_view,
            depth_ops: Some(wgpu::Operations {
                load: wgpu::LoadOp::Clear(1.0),
                store: wgpu::StoreOp::Store,
            }),
            stencil_ops: None,
        }),
        ..Default::default()
    }));

    let mut far_input = BrickFrameInput::for_camera(&map, BrickRevision(1), camera, &grade)
        .with_clip_from_world(clip);
    far_input.terrain_palette = Some(&palette);
    let far_diag = far_faces
        .encode_if_cheaper(&mut encoder, &target_view, &depth_view, [48, 48], far_input)
        .unwrap();
    assert!(far_diag.is_some(), "small stable page passes the ADR-0095 cost gate");

    let mut near_input = BrickFrameInput::for_camera(&map, BrickRevision(1), camera, &grade)
        .with_clip_from_world(clip);
    near_input.terrain_palette = Some(&palette);
    let near_diag = page_tracer
        .encode_with_prepass(&mut encoder, &target_view, &depth_view, None, false, near_input)
        .unwrap();
    assert_eq!(near_diag.trace_passes, 1);
    assert!(near_diag.brick_upload_bytes > 0);
    queue.submit([encoder.finish()]);
    device.poll(wgpu::PollType::wait_indefinitely()).unwrap();
}
