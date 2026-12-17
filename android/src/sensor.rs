use bevy::prelude::*;
use ndk_sys::*;
use std::{
    sync::{
        atomic::{AtomicBool, Ordering::Relaxed},
        Arc,
    },
    thread,
};

#[derive(Resource, Default)]
pub struct Tilt {
    active: Arc<AtomicBool>,
    sample: Arc<std::sync::Mutex<Option<(std::time::Instant, f32)>>>,
    value: f32,
    pub available: bool,
}

impl Tilt {
    pub fn read(&self) -> f32 {
        self.value
    }
    pub fn update(&mut self, on: bool) {
        self.active.store(on, Relaxed);
        let sample = *self.sample.lock().unwrap();
        self.available = on && crate::controls::fresh(sample.map(|(time, _)| time.elapsed()));
        self.value = sample.map_or(0., |(_, v)| v);
    }
    pub fn start() -> Self {
        let tilt = Self::default();
        let rotation = display_rotation().unwrap_or(1);
        let active = tilt.active.clone();
        let sample = tilt.sample.clone();

        // A dedicated looper keeps sensor events out of winit's activity queue.
        // All NDK pointers stay on their creating thread and the queue is
        // destroyed before the thread exits. Only scalar samples cross threads.
        thread::spawn(move || unsafe {
            let manager = ASensorManager_getInstance();
            if manager.is_null() {
                return;
            }
            let sensor =
                ASensorManager_getDefaultSensor(manager, ASENSOR_TYPE_ACCELEROMETER as i32);
            if sensor.is_null() {
                return;
            }
            let looper = ALooper_prepare(ALOOPER_PREPARE_ALLOW_NON_CALLBACKS as i32);
            if looper.is_null() {
                return;
            }
            let q = ASensorManager_createEventQueue(manager, looper, 1, None, std::ptr::null_mut());
            if q.is_null() {
                return;
            }
            let mut enabled = ASensorEventQueue_enableSensor(q, sensor) == 0;

            if enabled {
                ASensorEventQueue_setEventRate(q, sensor, 16667);
                while Arc::strong_count(&active) > 1 {
                    let wanted = active.load(Relaxed);
                    if !wanted {
                        if enabled {
                            ASensorEventQueue_disableSensor(q, sensor);
                            enabled = false;
                        }
                        thread::sleep(std::time::Duration::from_millis(100));
                        continue;
                    }
                    if !enabled {
                        enabled = ASensorEventQueue_enableSensor(q, sensor) == 0;
                        ASensorEventQueue_setEventRate(q, sensor, 16667);
                    }
                    if ALooper_pollOnce(
                        100,
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                        std::ptr::null_mut(),
                    ) != 1
                    {
                        continue;
                    }
                    let mut event = std::mem::zeroed();
                    while ASensorEventQueue_getEvents(q, &mut event, 1) == 1 {
                        let a = event.__bindgen_anon_1.__bindgen_anon_1.data;
                        let value = crate::controls::screen_tilt(rotation, a[0], a[1]);
                        if value.is_finite() {
                            *sample.lock().unwrap() =
                                Some((std::time::Instant::now(), value / 9.81));
                        }
                    }
                }
            }
            if enabled {
                ASensorEventQueue_disableSensor(q, sensor);
            }
            ASensorManager_destroyEventQueue(manager, q);
        });

        tilt
    }
}

// The activity is locked to landscape, so read rotation once at startup.
fn display_rotation() -> jni::errors::Result<i32> {
    let app = bevy::winit::ANDROID_APP.get().unwrap();
    // AndroidApp holds the VM and activity global reference for this call.
    let vm = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast())? };
    let mut env = vm.attach_current_thread()?;
    let activity = unsafe { jni::objects::JObject::from_raw(app.activity_as_ptr().cast()) };
    let result = env.with_local_frame(4, |env| {
        let manager = env
            .call_method(
                &activity,
                "getWindowManager",
                "()Landroid/view/WindowManager;",
                &[],
            )?
            .l()?;
        let display = env
            .call_method(
                manager,
                "getDefaultDisplay",
                "()Landroid/view/Display;",
                &[],
            )?
            .l()?;
        env.call_method(display, "getRotation", "()I", &[])?.i()
    });
    if result.is_err() {
        env.exception_clear()?;
    }
    result
}
