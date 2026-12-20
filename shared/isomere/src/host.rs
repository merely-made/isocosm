use std::cell::RefCell;
use std::rc::Rc;

use cambium_genet_winit_host::{AppCtx, HostHooks, TextureProducer};
use cambium_rootstock::meristem_bounds::RootView;

mod capture;

pub use cambium_genet_winit_host::desktop_window as game_window;

pub fn game_window_sheet(mut css: String) -> String {
    css.push_str(cambium::TITLE_BAR_CSS);
    css
}

pub use capture::{Capture, CaptureNames};

pub use cambium_genet_winit_host::{
    CloseDisposition, CloseRequest, FocusedTextSlot, HostOptions, HostWake, HostWindow, Init,
    KeyPress, ProducerError, Runner, WindowCommands,
};

pub type Ctx<'a, P> =
    AppCtx<'a, <P as Product>::State, <P as Product>::Logic, <P as Product>::View>;

pub const VIEWPORT_ERROR: &str = "Viewport unavailable";

pub enum NoProducer {}

impl TextureProducer for NoProducer {
    fn render(
        &mut self,
        _cx: &cambium_genet_winit_host::ProducerContext<'_>,
    ) -> Option<cambium_genet_winit_host::ProducedTexture> {
        match *self {}
    }
}

pub trait ScenarioLane<P: Product> {
    fn after_frame(&mut self, ctx: &mut Ctx<'_, P>);

    fn request_close(&mut self) {}

    fn wants_frames(&self) -> bool {
        true
    }
}

impl<P, Q> ScenarioLane<P> for mandrake::Lane<Q>
where
    P: Product,
    Q: mandrake::Product<State = P::State, Logic = P::Logic, View = P::View>,
{
    fn after_frame(&mut self, ctx: &mut Ctx<'_, P>) {
        mandrake::Lane::after_frame(self, ctx);
    }

    fn request_close(&mut self) {
        mandrake::Lane::request_close(self);
    }
}

pub trait Product: Sized + 'static {
    type State: 'static;
    type Logic: FnMut(&Self::State) -> Self::View + 'static;
    type View: RootView<Self::State>;
    type Producer: TextureProducer + 'static;

    const LOG_PREFIX: &'static str;

    fn viewport_keys(&self, ctx: &Ctx<'_, Self>, keys: &mut Vec<u64>) {
        let _ = (ctx, keys);
    }

    fn producer(&self, ctx: &Ctx<'_, Self>, key: u64) -> Option<Self::Producer> {
        let _ = (ctx, key);
        None
    }

    fn producer_properties(&self, key: u64) -> &'static [&'static str] {
        let _ = key;
        &["color"]
    }

    fn product_error(&self, ctx: &Ctx<'_, Self>) -> Option<String> {
        let _ = ctx;
        None
    }

    fn viewport_error(&self, key: u64, why: ProducerError) -> Option<String> {
        let _ = (key, why);
        None
    }

    const PUBLISHES_ERROR: bool = true;

    fn published_error(state: &Self::State) -> Option<&str> {
        let _ = state;
        None
    }

    fn publish_error(state: &mut Self::State, error: Option<String>) {
        let _ = (state, error);
    }

    fn closing(state: &Self::State) -> bool {
        let _ = state;
        false
    }

    fn frame(&mut self, ctx: &mut Ctx<'_, Self>) -> bool {
        let _ = ctx;
        false
    }

    fn capture_ready(&self, ctx: &Ctx<'_, Self>) -> bool {
        let _ = ctx;
        true
    }

    fn after_dispatch(&mut self, ctx: &mut Ctx<'_, Self>) {
        let _ = ctx;
    }

    fn prepare_presentation(
        &mut self,
        _ctx: &Ctx<'_, Self>,
        _proposed: cambium_rootstock::PresentedFrame,
    ) -> Option<cambium_rootstock::PreparedPresentationObserver> {
        None
    }

    fn after_frame(&mut self, ctx: &mut Ctx<'_, Self>) {
        let _ = ctx;
    }

    fn after_wake(&mut self, ctx: &mut Ctx<'_, Self>) {
        let _ = ctx;
    }

    fn close_request(
        &mut self,
        ctx: &mut Ctx<'_, Self>,
        request: CloseRequest,
    ) -> CloseDisposition {
        let _ = (ctx, request);
        CloseDisposition::Exit
    }

    fn focused_text(
        runner: &Runner<Self::State, Self::Logic, Self::View>,
    ) -> Option<FocusedTextSlot<Self::State>> {
        let _ = runner;
        None
    }

    fn key(
        &mut self,
        runner: &mut Runner<Self::State, Self::Logic, Self::View>,
        press: &KeyPress,
    ) -> bool {
        let _ = (runner, press);
        false
    }

    fn profiling(&self) -> bool {
        false
    }
}

pub struct Assembly<P: Product> {
    product: P,
    lanes: Vec<Box<dyn ScenarioLane<P>>>,
    capture: Option<Capture>,
    keys: Vec<u64>,
}

impl<P: Product> Assembly<P> {
    pub fn new(product: P) -> Self {
        Self {
            product,
            lanes: Vec::new(),
            capture: None,
            keys: Vec::new(),
        }
    }

    pub fn with_lane(mut self, lane: impl ScenarioLane<P> + 'static) -> Self {
        self.lanes.push(Box::new(lane));
        self
    }

    pub fn with_optional_lane(self, lane: Option<impl ScenarioLane<P> + 'static>) -> Self {
        match lane {
            Some(lane) => self.with_lane(lane),
            None => self,
        }
    }

    pub fn with_capture(mut self, capture: Option<Capture>) -> Self {
        self.capture = capture;
        self
    }

    fn register_leaves(&mut self, ctx: &mut Ctx<'_, P>) {
        self.keys.clear();
        self.product.viewport_keys(ctx, &mut self.keys);
        for index in 0..self.keys.len() {
            let key = self.keys[index];
            if ctx.producers.contains(key) {
                continue;
            }
            let Some(producer) = self.product.producer(ctx, key) else {
                continue;
            };
            let properties = self.product.producer_properties(key);
            if let Err(why) = ctx.producers.register(key, producer, properties) {
                eprintln!("[{}] producer {key:#x}: {why:?}", P::LOG_PREFIX);
            }
        }
    }

    fn error(&mut self, ctx: &mut Ctx<'_, P>) -> Option<String> {
        if let Some(error) = self.product.product_error(ctx) {
            return Some(error);
        }
        self.keys.clear();
        self.product.viewport_keys(ctx, &mut self.keys);
        for index in 0..self.keys.len() {
            let key = self.keys[index];
            let Some(why) = ctx.producers.error(key) else {
                continue;
            };
            return Some(
                self.product
                    .viewport_error(key, why)
                    .unwrap_or_else(|| viewport_error(why)),
            );
        }
        None
    }

    fn publish(&mut self, ctx: &mut Ctx<'_, P>) {
        if !P::PUBLISHES_ERROR {
            return;
        }
        let error = self.error(ctx);
        if P::published_error(ctx.runner.state()) == error.as_deref() {
            return;
        }
        ctx.runner.update(|state| P::publish_error(state, error));
        if let Some(window) = ctx.window {
            window.request_redraw();
        }
    }

    pub fn hooks(self) -> HostHooks<P::State, P::Logic, P::View> {
        let this = Rc::new(RefCell::new(self));
        let (frame, dispatch, after, wake, close, key, prepare) = (
            this.clone(),
            this.clone(),
            this.clone(),
            this.clone(),
            this.clone(),
            this.clone(),
            this.clone(),
        );
        HostHooks {
            prepare_presentation: Box::new(move |ctx, proposed| {
                prepare
                    .borrow_mut()
                    .product
                    .prepare_presentation(ctx, proposed)
            }),
            frame: Box::new(move |ctx| {
                let mut this = frame.borrow_mut();
                if P::closing(ctx.runner.state()) {
                    *ctx.close = true;
                }
                this.register_leaves(ctx);
                let busy = this.product.frame(ctx);
                let capturing = match &this.capture {
                    Some(capture) => {
                        let ready = this.product.capture_ready(ctx);
                        capture.arm::<P>(ctx, ready)
                    },
                    None => false,
                };
                busy || capturing || this.lanes.iter().any(|lane| lane.wants_frames())
            }),
            after_dispatch: Box::new(move |ctx| {
                dispatch.borrow_mut().product.after_dispatch(ctx);
            }),
            after_frame: Box::new(move |ctx| {
                let mut this = after.borrow_mut();
                this.publish(ctx);
                this.product.after_frame(ctx);
                for index in 0..this.lanes.len() {
                    this.lanes[index].after_frame(ctx);
                }
                if this.product.profiling() {
                    if let Some(profile) = ctx.frame_profile {
                        eprintln!("[{}] frame {}", P::LOG_PREFIX, profile.summary());
                    }
                }
            }),
            after_wake: Box::new(move |ctx| {
                wake.borrow_mut().product.after_wake(ctx);
            }),
            close_request: Box::new(move |ctx, request| {
                let mut this = close.borrow_mut();
                for index in 0..this.lanes.len() {
                    this.lanes[index].request_close();
                }
                if let Some(window) = ctx.window {
                    window.request_redraw();
                }
                this.product.close_request(ctx, request)
            }),
            focused_text: Box::new(P::focused_text),
            key_intercept: Box::new(move |runner, press| {
                key.borrow_mut().product.key(runner, press)
            }),
        }
    }

    pub fn run(
        self,
        options: HostOptions,
        init: impl FnOnce(&dyn HostWindow, &WindowCommands, &HostWake) -> Init<P::State, P::Logic>
        + 'static,
    ) -> Result<(), String> {
        cambium_genet_winit_host::run(options, init, self.hooks()).map_err(|why| why.to_string())
    }
}

pub fn viewport_error(why: ProducerError) -> String {
    format!("{VIEWPORT_ERROR}: {why:?}")
}
