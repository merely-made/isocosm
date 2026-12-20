use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use cambium_genet_winit_host::CaptureFrame;

use super::{Ctx, Product};

#[derive(Clone, Copy, Debug)]
pub struct CaptureNames {
    pub directory_var: &'static str,
    pub every_frame_var: &'static str,
    pub file: &'static str,
    pub log_prefix: &'static str,
}

pub struct Capture {
    names: CaptureNames,
    directory: Option<PathBuf>,
    every_frame: bool,
    saved: Arc<AtomicBool>,
    pending: Rc<RefCell<Option<(CaptureFrame, Instant)>>>,
}

const READBACK_LIMIT: Duration = Duration::from_secs(5);

impl Capture {
    pub fn from_env(names: CaptureNames) -> Self {
        Self {
            names,
            directory: std::env::var_os(names.directory_var).map(Into::into),
            every_frame: std::env::var(names.every_frame_var).is_ok_and(|value| value == "1"),
            saved: Arc::new(AtomicBool::new(false)),
            pending: Rc::default(),
        }
    }

    fn should_arm(&self, ready: bool) -> bool {
        self.directory.is_some()
            && (self.every_frame || (ready && !self.saved.load(Ordering::Acquire)))
    }

    pub fn arm<P: Product>(&self, ctx: &mut Ctx<'_, P>, ready: bool) -> bool {
        match self.finish() {
            Ok(true) => return true,
            Err(()) => return false,
            Ok(false) => {},
        }
        if !self.should_arm(ready) {
            return false;
        }
        let slot = self.pending.clone();
        let prefix = self.names.log_prefix;
        let wake = (!self.every_frame).then(|| ctx.wake.clone());
        *ctx.capture = Some(Box::new(move |result| match result {
            Ok(job) => {
                *slot.borrow_mut() = Some((job, Instant::now()));
                if let Some(wake) = wake { wake.wake(); }
            },
            Err(refusal) => eprintln!("[{prefix}] capture failed: {refusal}"),
        }));
        false
    }

    fn finish(&self) -> Result<bool, ()> {
        let mut slot = self.pending.borrow_mut();
        let Some((job, armed)) = slot.as_mut() else {
            return Ok(false);
        };
        let landed = if armed.elapsed() >= READBACK_LIMIT {
            Err(format!("native frame readback timed out after {} ms", READBACK_LIMIT.as_millis()))
        } else {
            match job.poll() {
                None => return Ok(true),
                Some(result) => result.map(|(_, pixels)| pixels).map_err(|refusal| refusal.to_string()),
            }
        };
        *slot = None;
        let prefix = self.names.log_prefix;
        let frame = match landed {
            Ok(frame) => frame,
            Err(error) => {
                eprintln!("[{prefix}] capture failed: {error}");
                return Err(());
            },
        };
        if !self.every_frame && self.saved.load(Ordering::Acquire) {
            return Ok(false);
        }
        let directory = self.directory.as_ref().expect("armed only with a directory");
        let path = directory.join(self.names.file);
        let pending = directory.join(format!("{}.tmp", self.names.file));
        let result = mandrake::write_png(&pending, &frame)
            .and_then(|()| std::fs::rename(&pending, &path).map_err(|why| why.to_string()));
        match result {
            Ok(()) => self.saved.store(true, Ordering::Release),
            Err(error) => {
                eprintln!("[{prefix}] capture failed: {error}");
                return Err(());
            },
        }
        Ok(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: CaptureNames = CaptureNames {
        directory_var: "ISOMERE_TEST_CAPTURE_DIR",
        every_frame_var: "ISOMERE_TEST_CAPTURE_EVERY_FRAME",
        file: "capture.png",
        log_prefix: "isomere",
    };

    fn capture(every_frame: bool, saved: bool) -> Capture {
        Capture {
            names: NAMES,
            directory: Some(PathBuf::from("receipt")),
            every_frame,
            saved: Arc::new(AtomicBool::new(saved)),
            pending: Rc::default(),
        }
    }

    #[test]
    fn ordinary_capture_waits_for_ready_and_stops_after_success() {
        let capture = capture(false, false);
        assert!(!capture.should_arm(false));
        assert!(capture.should_arm(true));
        capture.saved.store(true, Ordering::Release);
        assert!(!capture.should_arm(true));
    }

    #[test]
    fn every_frame_capture_remains_armed_while_the_product_settles() {
        let capture = capture(true, true);
        assert!(capture.should_arm(false));
        assert!(capture.should_arm(true));
    }

    #[test]
    fn no_directory_captures_nothing() {
        let mut capture = capture(true, false);
        capture.directory = None;
        assert!(!capture.should_arm(true));
    }
}
