package dev.rustcraft.game;

import android.content.ClipData;
import android.content.ClipboardManager;
import android.content.Intent;
import android.content.pm.ApplicationInfo;
import android.graphics.Rect;
import android.os.Build;
import android.os.Bundle;
import android.os.PersistableBundle;
import android.os.Process;
import android.os.SystemClock;
import android.text.InputType;
import android.view.ActionMode;
import android.view.HapticFeedbackConstants;
import android.view.InputDevice;
import android.view.KeyCharacterMap;
import android.view.KeyEvent;
import android.view.Menu;
import android.view.MenuItem;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowManager;
import android.view.inputmethod.EditorInfo;
import android.view.inputmethod.InputConnection;
import android.view.inputmethod.InputMethodManager;
import android.window.OnBackInvokedDispatcher;

import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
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
    /** What the world of a solo game is left to finish its save, as the activity goes. */
    private static final long SAVE_MILLISECONDS = 700;

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        writeLaunchArguments();
        super.onCreate(savedInstanceState);
        hideSystemBars();
        // a player who watches or thinks touches nothing for longer than the screen stays on
        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        setImeEditorInfoFields(inputTypeOf(KEYBOARD_TEXT), 0, imeOptionsOf(KEYBOARD_TEXT, false));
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

    /**
     * The keys of a keyboard, a gamepad or the phone go straight to the game, and Back, which
     * comes as a key before Android 13, as Escape. Once the soft keyboard has shown, the surface
     * keeps the focus, and GameTextInput would keep every key for its text: the game would see
     * neither Back nor Escape again. Only what the soft keyboard sends as keys goes to it, while a
     * text field has the focus.
     */
    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        if (event.getKeyCode() == KeyEvent.KEYCODE_BACK) {
            KeyEvent escape = asEscape(event);
            return event.getAction() == KeyEvent.ACTION_DOWN
                    ? onKeyDown(KeyEvent.KEYCODE_ESCAPE, escape)
                    : onKeyUp(KeyEvent.KEYCODE_ESCAPE, escape);
        }
        boolean paste = event.getKeyCode() == KeyEvent.KEYCODE_PASTE
                || (event.getKeyCode() == KeyEvent.KEYCODE_V && event.isCtrlPressed());
        if (paste && keyboardKind != NO_FIELD) {
            if (event.getAction() == KeyEvent.ACTION_DOWN) {
                paste();
            }
            return true;
        }
        boolean soft = (event.getFlags() & KeyEvent.FLAG_SOFT_KEYBOARD) != 0
                || event.getDeviceId() == KeyCharacterMap.VIRTUAL_KEYBOARD;
        if (soft && keyboardKind != NO_FIELD) {
            return super.dispatchKeyEvent(event);
        }
        return event.dispatch(this, getWindow().getDecorView().getKeyDispatcherState(), this);
    }

    /**
     * The game cannot start twice in one process, and Android would keep this one for the next
     * launch, or for the activity it makes again after a change it was not told of. GameActivity
     * waits here for the game to end, which nothing tells it to: the process ends instead, a
     * moment after the world was asked to save (`lifecycle.rs`, as the game was suspended).
     */
    @Override
    protected void onDestroy() {
        SystemClock.sleep(SAVE_MILLISECONDS);
        Process.killProcess(Process.myPid());
    }

    /**
     * The game ended on an error, which `why` tells from a device it cannot draw on (1): the
     * player reads so, and Android is told that the activity is over. It would otherwise start it
     * again as its process dies, and again, without end where the game cannot start. Called from
     * the game's thread, whose end this one may wait for.
     */
    public void stopped(int why) {
        startActivity(new Intent(this, StoppedActivity.class)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                .putExtra(StoppedActivity.GRAPHICS, why == 1));
        finishAndRemoveTask();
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
        WindowInsetsCompat insets = ViewCompat.getRootWindowInsets(getWindow().getDecorView());
        return insets == null ? keyboard
                : insets.getInsets(WindowInsetsCompat.Type.ime()).bottom;
    }

    /**
     * Copies `text`, which the game asks for (`platform::copy`): a code, sometimes a secret, which
     * Android does not show as it says it was copied.
     */
    public void copy(String text) {
        runOnUiThread(() -> {
            ClipData clip = ClipData.newPlainText("rustcraft", text);
            PersistableBundle extras = new PersistableBundle();
            // ClipDescription.EXTRA_IS_SENSITIVE, named from Android 13 on
            extras.putBoolean("android.content.extra.IS_SENSITIVE", true);
            clip.getDescription().setExtras(extras);
            getSystemService(ClipboardManager.class).setPrimaryClip(clip);
        });
    }

    /** Android's menu over the text field, while it shows. */
    private ActionMode pasteMenu;
    /** Where a finger last landed, on the game's surface. */
    private int touchX;
    private int touchY;

    /**
     * Shows Android's own menu to paste where the finger is, as the game asks for a finger held
     * on a text field (`soft_keyboard.rs`). `unused` is there for `platform::activity::tell`.
     */
    public void pasteMenu(int unused) {
        runOnUiThread(() -> {
            closePasteMenu();
            if (keyboardKind == NO_FIELD
                    || !getSystemService(ClipboardManager.class).hasPrimaryClip()) {
                return;
            }
            mSurfaceView.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS);
            pasteMenu = mSurfaceView.startActionMode(new ActionMode.Callback2() {
                @Override
                public boolean onCreateActionMode(ActionMode mode, Menu menu) {
                    menu.add(Menu.NONE, android.R.id.paste, 0, android.R.string.paste);
                    return true;
                }

                @Override
                public boolean onPrepareActionMode(ActionMode mode, Menu menu) {
                    return false;
                }

                @Override
                public boolean onActionItemClicked(ActionMode mode, MenuItem item) {
                    paste();
                    mode.finish();
                    return true;
                }

                @Override
                public void onDestroyActionMode(ActionMode mode) {
                    pasteMenu = null;
                }

                @Override
                public void onGetContentRect(ActionMode mode, View view, Rect rect) {
                    rect.set(touchX, touchY, touchX + 1, touchY + 1);
                }
            }, ActionMode.TYPE_FLOATING);
        });
    }

    private void closePasteMenu() {
        if (pasteMenu != null) {
            pasteMenu.finish();
        }
    }

    /**
     * Types the text of the clipboard into the field that has the focus. On one line: a new line
     * is the keyboard's Enter, and one copied along with a code would send the form.
     */
    private void paste() {
        ClipData clip = getSystemService(ClipboardManager.class).getPrimaryClip();
        if (clip == null || clip.getItemCount() == 0) {
            return;
        }
        String text = clip.getItemAt(0).coerceToText(this).toString()
                .trim().replaceAll("\\s*[\\r\\n]+\\s*", " ");
        InputConnection connection = mSurfaceView.onCreateInputConnection(new EditorInfo());
        if (connection != null && !text.isEmpty()) {
            connection.commitText(text, 1);
        }
    }

    /** The kinds of soft keyboard a text field asks for (`Keyboard` in `soft_keyboard.rs`). */
    private static final int KEYBOARD_TEXT = 0;
    private static final int KEYBOARD_SECRET = 1;
    private static final int KEYBOARD_NAME = 2;
    private static final int KEYBOARD_NUMBER = 3;
    /** Added to the kind of a field that another follows in its form. */
    private static final int NEXT = 16;
    /** No text field has the focus. */
    private static final int NO_FIELD = -1;

    /** The kind of keyboard the field that has the focus asked for, `NEXT` included. */
    private volatile int keyboardKind = NO_FIELD;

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
            case KEYBOARD_NUMBER:
                return InputType.TYPE_CLASS_NUMBER;
            default:
                return InputType.TYPE_CLASS_TEXT;
        }
    }

    /**
     * The soft keyboard leaves the game in sight above it, not a line of text of its own over the
     * whole screen: the game shows the text typed (`soft_keyboard.rs`).
     */
    private static int imeOptionsOf(int kind, boolean next) {
        int options = (next ? EditorInfo.IME_ACTION_NEXT : EditorInfo.IME_ACTION_DONE)
                | EditorInfo.IME_FLAG_NO_EXTRACT_UI | EditorInfo.IME_FLAG_NO_FULLSCREEN;
        if (kind != KEYBOARD_TEXT) {
            options |= EditorInfo.IME_FLAG_NO_PERSONALIZED_LEARNING;
        }
        return options;
    }

    /**
     * The keyboard of the text field that has the focus, or `NO_FIELD`, as the game says it
     * (`soft_keyboard.rs`), once the keyboard's text is the field's. GameActivity keeps one input
     * connection, with its text, for the whole run: the keyboard is told to read its settings and
     * the text again, or it would go on with the word it was at.
     */
    public void keyboardKind(int kindAndNext) {
        keyboardKind = kindAndNext;
        if (kindAndNext == NO_FIELD) {
            runOnUiThread(this::closePasteMenu);
            return;
        }
        boolean next = (kindAndNext & NEXT) != 0;
        int kind = kindAndNext & ~NEXT;
        runOnUiThread(() -> {
            closePasteMenu();
            setImeEditorInfoFields(inputTypeOf(kind), 0, imeOptionsOf(kind, next));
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
        if (event.getActionMasked() == MotionEvent.ACTION_DOWN) {
            closePasteMenu();
            touchX = (int) onSurface.getX();
            touchY = (int) onSurface.getY();
        }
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
