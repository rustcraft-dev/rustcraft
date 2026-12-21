package dev.rustcraft.game;

import android.content.pm.ApplicationInfo;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.text.InputType;
import android.view.HapticFeedbackConstants;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputMethodManager;
import android.window.OnBackInvokedDispatcher;

import androidx.core.graphics.Insets;
import androidx.core.view.WindowCompat;
import androidx.core.view.WindowInsetsCompat;
import androidx.core.view.WindowInsetsControllerCompat;

import com.google.androidgamesdk.GameActivity;

import java.io.File;
import java.io.FileOutputStream;
import java.io.IOException;
import java.nio.charset.StandardCharsets;

/**
 * The game's activity: GameActivity, which runs the game's library (`crates/android`) and hands it
 * the touches, the keys and the text of the soft keyboard. What only the Java side can do is
 * here: the screen kept whole (no system bars), Back made Escape, and
 * the arguments of a development launch.
 */
public class MainActivity extends GameActivity {
    /** Where the arguments of a development launch go, read by the game as it starts. */
    private static final String LAUNCH_ARGUMENTS = "launch-args.txt";

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        writeLaunchArguments();
        super.onCreate(savedInstanceState);
        hideSystemBars();
        setImeEditorInfoFields(inputTypeOf(KEYBOARD_TEXT), 0, imeOptionsOf(KEYBOARD_TEXT));
        // Back pauses the game or closes a menu, as Escape does on a keyboard, instead of
        // leaving the game. From Android 13 on, Back comes here and no longer as a key.
        if (Build.VERSION.SDK_INT >= 33) {
            getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
                    OnBackInvokedDispatcher.PRIORITY_DEFAULT, this::pressEscape);
        }
    }

    @Override
    public void onWindowFocusChanged(boolean hasFocus) {
        super.onWindowFocusChanged(hasFocus);
        // the bars come back with a swipe, and with the soft keyboard: hidden again after
        if (hasFocus) {
            hideSystemBars();
        }
    }

    /** Before Android 13, Back comes as a key: the game gets Escape instead. */
    @Override
    public boolean onKeyDown(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_BACK) {
            return super.onKeyDown(KeyEvent.KEYCODE_ESCAPE, asEscape(event));
        }
        return super.onKeyDown(keyCode, event);
    }

    @Override
    public boolean onKeyUp(int keyCode, KeyEvent event) {
        if (keyCode == KeyEvent.KEYCODE_BACK) {
            return super.onKeyUp(KeyEvent.KEYCODE_ESCAPE, asEscape(event));
        }
        return super.onKeyUp(keyCode, event);
    }

    private static KeyEvent asEscape(KeyEvent event) {
        return new KeyEvent(event.getDownTime(), event.getEventTime(), event.getAction(),
                KeyEvent.KEYCODE_ESCAPE, event.getRepeatCount(), event.getMetaState());
    }

    private void pressEscape() {
        long now = SystemClock.uptimeMillis();
        super.onKeyDown(KeyEvent.KEYCODE_ESCAPE,
                new KeyEvent(now, now, KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_ESCAPE, 0));
        super.onKeyUp(KeyEvent.KEYCODE_ESCAPE,
                new KeyEvent(now, now, KeyEvent.ACTION_UP, KeyEvent.KEYCODE_ESCAPE, 0));
    }

    /** The game fills the screen: no status bar, no navigation bar, until a swipe from an edge. */
    private void hideSystemBars() {
        WindowCompat.setDecorFitsSystemWindows(getWindow(), false);
        WindowInsetsControllerCompat controller =
                WindowCompat.getInsetsController(getWindow(), getWindow().getDecorView());
        controller.hide(WindowInsetsCompat.Type.systemBars());
        controller.setSystemBarsBehavior(
                WindowInsetsControllerCompat.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
    }

    /** What the notch takes of each edge of the screen, and the soft keyboard of its foot. */
    private volatile Insets cutout = Insets.NONE;
    private volatile int keyboard = 0;

    /**
     * Keeps what the notch and the soft keyboard cover, for the game, which fills the whole
     * screen and keeps only its buttons clear of them (`widgets/safe_area.rs`,
     * `widgets/soft_keyboard.rs`).
     */
    @Override
    public WindowInsetsCompat onApplyWindowInsets(View view, WindowInsetsCompat insets) {
        cutout = insets.getInsets(WindowInsetsCompat.Type.displayCutout());
        keyboard = insets.getInsets(WindowInsetsCompat.Type.ime()).bottom;
        return super.onApplyWindowInsets(view, insets);
    }

    public int insetLeft() {
        return cutout.left;
    }

    public int insetTop() {
        return cutout.top;
    }

    public int insetRight() {
        return cutout.right;
    }

    public int insetBottom() {
        return cutout.bottom;
    }

    /** The height of the soft keyboard in pixels, 0 while it is closed. */
    public int keyboardHeight() {
        return keyboard;
    }

    /** The kinds of soft keyboard a text field asks for (`Keyboard` in `soft_keyboard.rs`). */
    private static final int KEYBOARD_TEXT = 0;
    private static final int KEYBOARD_SECRET = 1;
    private static final int KEYBOARD_NAME = 2;

    /** The kind of keyboard the fields last asked for. */
    private volatile int keyboardKind = KEYBOARD_TEXT;

    private static int inputTypeOf(int kind) {
        switch (kind) {
            // a password: no suggestion and no correction, which the player could not see under
            // the bullets, and nothing learnt of it
            case KEYBOARD_SECRET:
                return InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_PASSWORD;
            // a name or a code, typed as it is: no suggestion, no correction, no capital added.
            // Keyboards that ignore NO_SUGGESTIONS still honour a visible password
            case KEYBOARD_NAME:
                return InputType.TYPE_CLASS_TEXT | InputType.TYPE_TEXT_VARIATION_VISIBLE_PASSWORD
                        | InputType.TYPE_TEXT_FLAG_NO_SUGGESTIONS;
            default:
                return InputType.TYPE_CLASS_TEXT;
        }
    }

    /**
     * The soft keyboard leaves the game in sight above it, not a line of text of its own over the
     * whole screen: the game shows the text typed (`soft_keyboard.rs`).
     */
    private static int imeOptionsOf(int kind) {
        int options = EditorInfo.IME_ACTION_DONE | EditorInfo.IME_FLAG_NO_EXTRACT_UI
                | EditorInfo.IME_FLAG_NO_FULLSCREEN;
        if (kind != KEYBOARD_TEXT) {
            options |= EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING;
        }
        return options;
    }

    /**
     * The keyboard for the text field that takes the focus, as the game says it
     * (`soft_keyboard.rs`), before it gives the keyboard the field's text. GameActivity keeps one
     * input connection, with its text, for the whole run: the keyboard is only told to read its
     * settings again.
     */
    public void keyboardKind(int kind) {
        if (kind == keyboardKind) {
            return;
        }
        keyboardKind = kind;
        runOnUiThread(() -> {
            setImeEditorInfoFields(inputTypeOf(kind), 0, imeOptionsOf(kind));
            InputMethodManager input = getSystemService(InputMethodManager.class);
            if (input != null && mSurfaceView != null) {
                input.restartInput(mSurfaceView);
            }
        });
    }

    /**
     * The activity gets the touches in the window's coordinates, the game reads them in its
     * surface's: they move by where the surface is in the window, else
     * every touch lands that far beside what it points at.
     */
    @Override
    public boolean onTouchEvent(MotionEvent event) {
        MotionEvent onSurface = onSurface(event);
        boolean handled = super.onTouchEvent(onSurface);
        onSurface.recycle();
        return handled;
    }

    @Override
    public boolean onGenericMotionEvent(MotionEvent event) {
        if (!event.isFromSource(InputDevice.SOURCE_CLASS_POINTER)) {
            return super.onGenericMotionEvent(event);
        }
        MotionEvent onSurface = onSurface(event);
        boolean handled = super.onGenericMotionEvent(onSurface);
        onSurface.recycle();
        return handled;
    }

    private MotionEvent onSurface(MotionEvent event) {
        int[] origin = new int[2];
        mSurfaceView.getLocationInWindow(origin);
        MotionEvent copy = MotionEvent.obtain(event);
        copy.offsetLocation(-origin[0], -origin[1]);
        return copy;
    }

    /**
     * A short vibration, as the game asks for it (`input/touch/haptics.rs`): 0 a tick, 1 a click,
     * 2 a heavy one. The effects of the system, tuned for the phone's motor, which need no
     * permission and follow the player's choice of touch feedback.
     */
    public void haptic(int kind) {
        int effect = kind == 0 ? HapticFeedbackConstants.CLOCK_TICK
                : kind == 1 ? HapticFeedbackConstants.VIRTUAL_KEY
                : HapticFeedbackConstants.LONG_PRESS;
        runOnUiThread(() -> mSurfaceView.performHapticFeedback(effect));
    }

    /**
     * Writes the arguments of a development launch (`adb shell am start ... --es args "..."`,
     * which `just android` passes) where the game reads them, or removes those of the last one.
     * A release build takes none: another app could otherwise launch it with any.
     */
    private void writeLaunchArguments() {
        File file = new File(getFilesDir(), LAUNCH_ARGUMENTS);
        boolean debuggable = (getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0;
        String arguments = debuggable ? getIntent().getStringExtra("args") : null;
        if (arguments == null) {
            file.delete();
            return;
        }
        try (FileOutputStream out = new FileOutputStream(file)) {
            out.write(arguments.getBytes(StandardCharsets.UTF_8));
        } catch (IOException e) {
            file.delete();
        }
    }
}
