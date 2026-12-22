//! What the device the client runs on is played with. `web::IS_WEB` says what a page lacks (files,
//! a server of its own, quitting); this says how the player holds the game.

/// Whether the client runs on Android, a phone or a tablet (`crates/android`).
pub const IS_ANDROID: bool = cfg!(target_os = "android");

/// Whether the client runs on iOS, an iPhone or an iPad (`crates/ios`).
pub const IS_IOS: bool = cfg!(target_os = "ios");

/// Whether the client runs on a phone or a tablet, Android or iOS: its settings, its scale and
/// its controls are those of a touch screen.
pub const IS_MOBILE: bool = IS_ANDROID || IS_IOS;

/// Whether the game can close itself: not in a page, nor on iOS, where an app stays until the
/// player closes it (winit ignores the exit there).
pub const CAN_QUIT: bool = !crate::web::IS_WEB && !IS_IOS;

/// Whether the fingers are the input the device is played with first: the touch controls show
/// from the start, before any touch, and the hints of keyboard keys are left out.
pub const TOUCH_FIRST: bool = IS_MOBILE;

/// Puts `text` on the clipboard of the system, and says whether it is there. Bevy's own clipboard
/// has none on Android: it would keep the text to the game.
pub fn copy(clipboard: Option<&mut bevy::clipboard::Clipboard>, text: &str) -> bool {
    #[cfg(target_os = "android")]
    {
        let _ = clipboard;
        activity::tell_text("copy", text)
    }
    #[cfg(not(target_os = "android"))]
    clipboard.is_some_and(|clipboard| clipboard.set_text(text.to_string()).is_ok())
}

/// What only the Java side of Android can do, asked of the game's activity (`MainActivity`).
#[cfg(target_os = "android")]
pub mod activity {
    use jni::objects::{JObject, JValue};
    use jni::JNIEnv;

    /// Calls `method` of the activity, which takes `argument` and returns nothing. A failure is
    /// only logged: nothing the game does waits on it.
    pub fn tell(method: &str, argument: i32) {
        with_activity(|env, activity| {
            env.call_method(activity, method, "(I)V", &[JValue::Int(argument)])
                .map(|_| ())
        });
    }

    /// Calls `method` of the activity, which takes `text` and returns nothing, and says whether it
    /// was called.
    pub fn tell_text(method: &str, text: &str) -> bool {
        with_activity(|env, activity| {
            // the thread stays attached: its local references are its own to free
            let text = env.auto_local(env.new_string(text)?);
            env.call_method(
                activity,
                method,
                "(Ljava/lang/String;)V",
                &[JValue::Object(&text)],
            )
            .map(|_| ())
        })
        .is_some()
    }

    /// The number `method` of the activity returns, 0 when it cannot be asked.
    pub fn ask(method: &str) -> i32 {
        with_activity(|env, activity| env.call_method(activity, method, "()I", &[])?.i())
            .unwrap_or_default()
    }

    fn with_activity<T>(
        call: impl FnOnce(&mut JNIEnv, &JObject) -> jni::errors::Result<T>,
    ) -> Option<T> {
        let app = bevy::android::ANDROID_APP.get()?;
        // SAFETY: android-activity holds the VM and a global reference to the activity for as
        // long as the app runs; the object made of it is not dropped as a local one
        let result = unsafe { jni::JavaVM::from_raw(app.vm_as_ptr().cast()) }.and_then(|vm| {
            let mut env = vm.attach_current_thread_permanently()?;
            let activity = unsafe { JObject::from_raw(app.activity_as_ptr().cast()) };
            let result = call(&mut env, &activity);
            if result.is_err() {
                let _ = env.exception_clear();
            }
            result
        });
        result
            .inspect_err(|err| log::warn!("The activity did not answer: {err}"))
            .ok()
    }
}

/// An alert of iOS itself, for when the game can draw nothing any more.
#[cfg(target_os = "ios")]
pub mod alert {
    use block2::RcBlock;
    use objc2_foundation::{MainThreadMarker, NSString};
    use objc2_ui_kit::{
        UIAlertAction, UIAlertActionStyle, UIAlertController, UIAlertControllerStyle, UIApplication,
    };

    /// Shows `text` over the game with one button, `quit`, which ends the process: winit cannot
    /// leave its event loop on iOS. To be called from the main thread.
    pub fn close_with(text: &str, quit: &str) {
        let Some(main_thread) = MainThreadMarker::new() else {
            log::error!("The alert is not shown: this is not the main thread");
            return;
        };
        #[expect(deprecated, reason = "winit makes its window without a scene")]
        let windows = UIApplication::sharedApplication(main_thread).windows();
        let Some(screen) = windows
            .iter()
            .find_map(|window| window.rootViewController())
        else {
            log::error!("The alert is not shown: the game has no window");
            return;
        };
        let title = NSString::from_str("rustcraft"); // i18n: the name of the game
        let text = NSString::from_str(text);
        let quit = NSString::from_str(quit);
        let leave = RcBlock::new(|_| std::process::exit(1));
        // SAFETY: calls of UIKit from its main thread, with objects that it retains
        unsafe {
            let alert = UIAlertController::alertControllerWithTitle_message_preferredStyle(
                Some(&title),
                Some(&text),
                UIAlertControllerStyle::Alert,
                main_thread,
            );
            alert.addAction(&UIAlertAction::actionWithTitle_style_handler(
                Some(&quit),
                UIAlertActionStyle::Default,
                Some(&leave),
                main_thread,
            ));
            screen.presentViewController_animated_completion(&alert, true, None);
        }
    }
}
