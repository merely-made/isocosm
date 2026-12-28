use super::*;
use cambium_rootstock::{ProducedTexture,ProducerContext,TextureProducer};
use isometer::{
    BodySignature, DeclaredExtentVolumes, FrameRequest, HorizonResidency, PagedTerrain, Residency,
    ResidencySettings, Scene, SceneBody, SceneFrame, SceneProducer, SceneSignature, SceneSource,
    SceneVolumes, SubjectKey, TerrainSource,
};
use isometer::lens::Grade;
use crate::producer::{BODY_BUDGET,PALETTE};

pub struct Producer {handle:SceneHandle,inner:SceneProducer<Source>}

impl Producer {
    pub fn new(handle:SceneHandle) -> Self {Self {inner:SceneProducer::new(Source::new(handle.clone())),handle}}
}

impl TextureProducer for Producer {
    fn render(&mut self,cx:&ProducerContext<'_>) -> Option<ProducedTexture> {
        let core = &cx.core.renderer().wgpu_device.core;
        if &core.device != cx.device || &core.queue != cx.queue {
            self.handle.clear();
            *self.handle.error.borrow_mut() = Some("Eponym picture GPU differs from the current RenderCore".into());
            return None;
        }
        self.inner.render(cx)
    }
    fn suspend(&mut self) {self.inner.suspend();}
    fn retire(&mut self) {self.inner.retire();}
}

struct Source {
    handle:SceneHandle,scene:Option<Scene>,size:[u32;2],
    gpu:Option<(wgpu::Device,wgpu::Queue)>,terrain:Option<[u64;4]>,
    horizon:Option<HorizonResidency<isometer::GroundBacking>>,
    near_residency:std::cell::RefCell<Residency>,
    outer_residency:std::cell::RefCell<Residency>,
    last_horizon:isometer::HorizonStats,
    blank:Option<(wgpu::Texture,wgpu::TextureView,[u32;2])>,presented:Option<SlabCamera>,
}

impl Source {
    fn new(handle:SceneHandle) -> Self {
        let limits = isometer::lens::AtlasLimits::DEFAULT;
        Self {
            handle,scene:None,size:[0;2],gpu:None,terrain:None,horizon:None,
            near_residency:std::cell::RefCell::new(Residency::new(ResidencySettings::default(), limits)),
            outer_residency:std::cell::RefCell::new(Residency::new(ResidencySettings::default(), limits)),
            last_horizon:Default::default(),
            blank:None,presented:None,
        }
    }
    fn ensure(&mut self,r:&FrameRequest<'_>) -> Result<(),String> {
        if let Some((device,queue)) = &self.gpu {
            if device != r.device || queue != r.queue {return Err("Eponym picture cannot migrate to another GPU".into());}
        } else {self.gpu=Some((r.device.clone(),r.queue.clone()));}
        let size=[r.size[0].max(1),r.size[1].max(1)];
        if self.scene.is_none() {
            self.scene=Some(Scene::new(r.device.clone(),r.queue.clone(),size[0],size[1])?);
            self.terrain=None;
        } else if self.size!=size {self.scene.as_mut().unwrap().resize(size[0],size[1]);}
        self.size=size;
        Ok(())
    }
    fn empty(&mut self,r:&FrameRequest<'_>) -> wgpu::TextureView {
        let size=[r.size[0].max(1),r.size[1].max(1)];
        if self.blank.as_ref().is_none_or(|blank|blank.2!=size) {
            let texture=r.device.create_texture(&wgpu::TextureDescriptor {
                label:Some("withdrawn Eponym picture"),size:wgpu::Extent3d {width:size[0],height:size[1],depth_or_array_layers:1},
                mip_level_count:1,sample_count:1,dimension:wgpu::TextureDimension::D2,
                format:wgpu::TextureFormat::Rgba8Unorm,
                usage:wgpu::TextureUsages::RENDER_ATTACHMENT|wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats:&[],
            });
            let view=texture.create_view(&Default::default());
            self.blank=Some((texture,view,size));
        }
        let mut encoder=r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {label:Some("clear withdrawn Eponym picture")});
        {
            let _pass=encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
                label:Some("withdrawn Eponym picture"),
                color_attachments:&[Some(wgpu::RenderPassColorAttachment {
                    view:&self.blank.as_ref().unwrap().1,depth_slice:None,resolve_target:None,
                    ops:wgpu::Operations {load:wgpu::LoadOp::Clear(wgpu::Color::BLACK),store:wgpu::StoreOp::Store},
                })],depth_stencil_attachment:None,timestamp_writes:None,occlusion_query_set:None,multiview_mask:None,
            });
        }
        r.queue.submit(Some(encoder.finish()));
        self.presented=None;
        self.blank.as_ref().unwrap().1.clone()
    }
}

impl SceneSource for Source {
    fn inputs(&mut self,r:&FrameRequest<'_>) -> Result<SceneSignature,String> {
        let Some(input)=self.handle.input.borrow().clone() else {
            return Ok(SceneSignature {size:r.size,..Default::default()});
        };
        let p=&input.picture.presentation;
        let bodies=input.picture.bodies.iter().map(|body|BodySignature {
            subject:SubjectKey(body.entity),revision:body.revision,pose:feet_pose(body,p.scale),
            scale:p.scale,grounded:true,
            tint:if Some(body.entity)==input.picture.played {p.played_tint}else{p.other_tint},
            always_visible:Some(body.entity)==input.picture.played,
        }).collect();
        let mut host=input.picture.fingerprint.to_vec();host.push(u64::from(input.turn));
        self.handle.bodies.get().sign(&mut host);
        Ok(SceneSignature {size:r.size,render_scale:r.render_scale,camera:Some(input.camera(r.aspect)?),
            terrain_revision:Some(input.picture.fingerprint[0]),bodies,host})
    }
    fn needs_animation_frame(&self) -> bool {
        self.handle.available() && self.scene.as_ref().is_some_and(Scene::hybrid_needs_frame)
    }
    fn frame(&mut self,r:&FrameRequest<'_>) -> Result<Option<wgpu::TextureView>,String> {
        self.ensure(r)?;
        let input=self.handle.input.borrow().clone();
        let Some(input)=input else {return Ok(Some(self.empty(r)));};
        let result=(|| {
            let camera=input.camera(r.aspect)?;
            let picture=&input.picture;
            let p=&picture.presentation;
            let scene=self.scene.as_mut().ok_or("Eponym picture scene is absent")?;
            let limits = scene.atlas_limits();
            if self.terrain!=Some(picture.fingerprint) {
                let ground = std::sync::Arc::new(picture.volume.ground().clone());
                match &mut self.horizon {
                    Some(h) => h.update_ground(ground),
                    None => self.horizon = Some(HorizonResidency::for_ground(ground)),
                }
                self.near_residency.borrow_mut().rebuild();
                self.outer_residency.borrow_mut().rebuild();
                self.terrain=Some(picture.fingerprint);
            }
            let horizon = self.horizon.as_mut().ok_or("Eponym horizon residency absent")?;
            let (bands, frames, stats) = horizon.frame(camera, 1, limits)?;
            for (pool, max_atlas_bytes) in [&self.near_residency, &self.outer_residency].into_iter().zip(stats.atlas_bytes) {
                if max_atlas_bytes > 0 {
                    pool.borrow_mut().set_limits(isometer::lens::AtlasLimits { max_atlas_bytes, ..limits });
                }
            }
            if stats.cell != self.last_horizon.cell || stats.anchor != self.last_horizon.anchor {
                self.near_residency.borrow_mut().rebuild();
                self.outer_residency.borrow_mut().rebuild();
            } else if (stats.examined_radius, stats.examined_centre)
                != (self.last_horizon.examined_radius, self.last_horizon.examined_centre)
            {
                self.outer_residency.borrow_mut().rebuild();
            }
            self.last_horizon = stats;
            let revision = picture.volume.ground().revision();
            let near = PagedTerrain::new(&self.near_residency, &bands[0], &frames[0], revision);
            let outer = (!frames[1].keys.is_empty())
                .then(|| PagedTerrain::new(&self.outer_residency, &bands[1], &frames[1], revision));
            let rebased_camera = bands[0].rebased_camera(camera);
            let volumes=DeclaredExtentVolumes::from_documents(picture.bodies.iter().map(|body|&body.document),p.material);
            let bodies:Vec<_>=picture.bodies.iter().map(|body|SceneBody {
                subject:SubjectKey(body.entity),document:&body.document,pose:feet_pose(body,p.scale),
                scale:p.scale,grounded:true,tint:if Some(body.entity)==picture.played {p.played_tint}else{p.other_tint},
                materials:&[],always_visible:Some(body.entity)==picture.played,damage:&[],
            }).collect();
            let mut encoder=r.device.create_command_encoder(&wgpu::CommandEncoderDescriptor {label:Some("borrowed Eponym scene")});
            let mut body_presentation = self.handle.bodies.get();
            scene.render_with_outer(
                &mut encoder,
                SceneFrame {camera:rebased_camera,bodies:&bodies,volumes:SceneVolumes::DeclaredSolid(&volumes),
                    terrain:Some(&near as &dyn TerrainSource),dirty:&[],grade:Grade::retro(PALETTE),
                    terrain_appearance:None,body_budget:BODY_BUDGET,capsules:None},
                &mut body_presentation,
                outer.as_ref().map(|s| s as &dyn TerrainSource),
            )?;
            r.queue.submit(Some(encoder.finish()));
            self.presented=Some(camera);
            Ok::<_,String>(scene.encoded_view().clone())
        })();
        match result {
            Ok(view)=>Ok(Some(view)),
            Err(why)=>{self.handle.clear();*self.handle.error.borrow_mut()=Some(why);Ok(Some(self.empty(r)))},
        }
    }
    fn presented_camera(&self)->Option<SlabCamera> {self.presented}
    fn cached_bodies(&self)->usize {self.scene.as_ref().map_or(0,Scene::cached_bodies)}
    fn retire(&mut self) {self.scene=None;self.gpu=None;self.terrain=None;self.horizon=None;self.last_horizon=Default::default();self.blank=None;self.presented=None;self.size=[0;2];}
}

fn feet_pose(body:&eponym_play::contract::mode::PictureBody,scale:f32)->isometer::Pose {
    use isometer::core::Yaw;
    let feet=body.pose.position.map(|n|n as f32/eponym_play::MOTION_SCALE as f32);
    let bounds=body.document.aabb();
    let x=(bounds.min[0] as f32+bounds.max[0] as f32)*0.5;
    let z=(bounds.min[2] as f32+bounds.max[2] as f32)*0.5;
    let (centre,yaw)=match body.yaw {
        Yaw::Zero=>([x,z],0.0),
        Yaw::Quarter=>([z,-x],std::f32::consts::FRAC_PI_2),
        Yaw::Half=>([-x,-z],std::f32::consts::PI),
        Yaw::ThreeQuarter=>([-z,x],-std::f32::consts::FRAC_PI_2),
    };
    isometer::Pose {position:[feet[0]-centre[0]*scale,feet[1],feet[2]-centre[1]*scale],yaw_radians:yaw}
}
