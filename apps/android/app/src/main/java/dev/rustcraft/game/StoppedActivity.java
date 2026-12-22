package dev.rustcraft.game;

import android.app.Activity;
import android.app.AlertDialog;
import android.os.Bundle;

/**
 * Says that the game has stopped, in a process of its own, which outlives the game's
 * (`MainActivity.stopped`).
 */
public class StoppedActivity extends Activity {
    static final String GRAPHICS = "graphics";

    @Override
    protected void onCreate(Bundle savedInstanceState) {
        super.onCreate(savedInstanceState);
        boolean graphics = getIntent().getBooleanExtra(GRAPHICS, false);
        new AlertDialog.Builder(this)
                .setTitle(R.string.app_name)
                .setMessage(graphics ? R.string.stopped_graphics : R.string.stopped)
                .setPositiveButton(android.R.string.ok, null)
                .setOnDismissListener(dialog -> finish())
                .show();
    }
}
