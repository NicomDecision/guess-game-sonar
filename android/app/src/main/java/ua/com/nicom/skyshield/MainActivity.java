package ua.com.nicom.skyshield;

import android.app.NativeActivity;
import android.content.Context;
import android.graphics.Color;
import android.media.AudioManager;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.view.KeyEvent;
import android.view.View;
import android.view.Window;
import android.widget.Toast;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;
import java.util.UUID;

public final class MainActivity extends NativeActivity {

  static {
    // NativeActivity loads its library through native code; Java JNI lookup needs it too.
    System.loadLibrary("skyshield_game");
  }

  private static final String LAUNCH_ID = "launch_id";
  private final GestureBackToExit gestureBackToExit = new GestureBackToExit();
  private long launchId;
  private OnBackInvokedCallback backCallback;
  private final BackLifecycle backLifecycle = new BackLifecycle();
  private boolean statusBarStylePending;
  private int statusBarColor;
  private boolean statusBarDarkBackground;

  private native void nativeBack(long lifecycle, long pressedAt);

  private native void clearPendingBack();

  @Override
  public void onCreate(Bundle savedInstanceState) {
    launchId =
      savedInstanceState != null && savedInstanceState.containsKey(LAUNCH_ID)
        ? savedInstanceState.getLong(LAUNCH_ID)
        : UUID.randomUUID().getMostSignificantBits();
    super.onCreate(savedInstanceState);
    setVolumeControlStream(AudioManager.STREAM_MUSIC);
    enableEdgeToEdge();
    // API 33+ routes both the back gesture and the nav-bar button here.
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      backCallback = this::requestBack;
      getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
        OnBackInvokedDispatcher.PRIORITY_DEFAULT,
        backCallback
      );
    }
  }

  @Override
  protected void onResume() {
    super.onResume();
    backLifecycle.resume();
  }

  @Override
  protected void onPause() {
    clearPendingBack();
    backLifecycle.pause();
    gestureBackToExit.reset();
    super.onPause();
  }

  @Override
  protected void onSaveInstanceState(Bundle outState) {
    outState.putLong(LAUNCH_ID, launchId);
    super.onSaveInstanceState(outState);
  }

  public long getLaunchId() {
    return launchId;
  }

  // NativeActivity takes the window's input queue, so Java dispatchKeyEvent never
  // runs. The Rust input loop consumes volume keys and calls back into this method.
  public void adjustVolume(int keyCode) {
    AudioManager audio = (AudioManager) getSystemService(Context.AUDIO_SERVICE);
    if (audio == null) {
      return;
    }
    int direction;
    if (keyCode == KeyEvent.KEYCODE_VOLUME_UP) {
      direction = AudioManager.ADJUST_RAISE;
    } else if (keyCode == KeyEvent.KEYCODE_VOLUME_DOWN) {
      direction = AudioManager.ADJUST_LOWER;
    } else {
      direction = audio.isStreamMute(AudioManager.STREAM_MUSIC)
        ? AudioManager.ADJUST_UNMUTE
        : AudioManager.ADJUST_MUTE;
    }
    try {
      audio.adjustStreamVolume(
        AudioManager.STREAM_MUSIC,
        direction,
        AudioManager.FLAG_SHOW_UI
      );
    } catch (RuntimeException ignored) {
      // System volume is not worth crashing the game over.
    }
  }

  @Override
  public void onDestroy() {
    if (backCallback != null) {
      getOnBackInvokedDispatcher().unregisterOnBackInvokedCallback(
        backCallback
      );
    }
    super.onDestroy();
  }

  // Lay the native surface out behind the system bars so the content rect
  // (and thus gpui-mobile's safe-area insets) reports the status bar height.
  // The Rust UI pads itself by that inset.
  private void enableEdgeToEdge() {
    Window window = getWindow();
    window.setStatusBarColor(Color.TRANSPARENT);
    View decor = window.getDecorView();
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
      window.setDecorFitsSystemWindows(false);
    } else {
      decor.setSystemUiVisibility(
        View.SYSTEM_UI_FLAG_LAYOUT_STABLE |
          View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
      );
    }
  }

  public void setStatusBarStyle(int color, boolean darkBackground) {
    runOnUiThread(() -> {
      if (isFinishing() || isDestroyed()) {
        return;
      }
      statusBarColor = color;
      statusBarDarkBackground = darkBackground;
      statusBarStylePending = true;
      applyStatusBarStyle();
    });
  }

  @Override
  public void onAttachedToWindow() {
    super.onAttachedToWindow();
    applyStatusBarStyle();
  }

  @Override
  public void onWindowFocusChanged(boolean hasFocus) {
    super.onWindowFocusChanged(hasFocus);
    if (hasFocus) {
      applyStatusBarStyle();
    }
  }

  private void applyStatusBarStyle() {
    if (!statusBarStylePending || isFinishing() || isDestroyed()) {
      return;
    }
    Window window = getWindow();
    window.setStatusBarColor(statusBarColor | 0xff000000);
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
      android.view.WindowInsetsController controller =
        window.getInsetsController();
      if (controller == null) {
        return;
      }
      int mask =
        android.view.WindowInsetsController.APPEARANCE_LIGHT_STATUS_BARS;
      controller.setSystemBarsAppearance(
        statusBarDarkBackground ? 0 : mask,
        mask
      );
    } else {
      View decor = window.getDecorView();
      int flags = decor.getSystemUiVisibility();
      int mask = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR;
      decor.setSystemUiVisibility(
        statusBarDarkBackground ? flags & ~mask : flags | mask
      );
    }
    statusBarStylePending = false;
  }

  public void playHaptic(int cue) {
    long[] timings;
    int[] amplitudes = null;
    switch (cue) {
      case 0:
        timings = new long[] { 0, 30 };
        break;
      case 1:
        timings = new long[] { 0, 40, 60, 80 };
        break;
      case 2:
        timings = new long[] { 0, 100, 60, 100 };
        break;
      case 3:
        timings = new long[] { 0, 20, 60, 35 };
        amplitudes = new int[] { 0, 90, 0, 200 };
        break;
      case 4:
        timings = new long[] { 0, 35, 60, 20 };
        amplitudes = new int[] { 0, 200, 0, 90 };
        break;
      case 5:
        timings = new long[] { 0, 70, 40, 70, 40, 70 };
        amplitudes = new int[] { 0, 255, 0, 255, 0, 255 };
        break;
      default:
        return;
    }
    try {
      Vibrator vibrator = (Vibrator) getSystemService(VIBRATOR_SERVICE);
      if (vibrator != null && vibrator.hasVibrator()) {
        VibrationEffect effect =
          amplitudes == null
            ? VibrationEffect.createWaveform(timings, -1)
            : VibrationEffect.createWaveform(timings, amplitudes, -1);
        vibrator.vibrate(effect);
      }
    } catch (RuntimeException ignored) {
      // Haptics are optional on devices without a working vibrator service.
    }
  }

  private void requestBack() {
    long pressedAt = SystemClock.elapsedRealtime();
    long generation = backLifecycle.generation();
    if (backLifecycle.accepts(generation)) {
      nativeBack(generation, pressedAt);
    }
  }

  public void legacyBackKey() {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.TIRAMISU) {
      // shortcut: GPUI drops the native event time; upgrade when its key callback exposes it.
      long pressedAt = SystemClock.elapsedRealtime();
      long generation = backLifecycle.generation();
      runOnUiThread(() -> {
        if (backLifecycle.accepts(generation)) {
          nativeBack(generation, pressedAt);
        }
      });
    }
  }

  public void completeBackPress(
    long generation,
    long pressedAt,
    boolean exitCandidate
  ) {
    runOnUiThread(() -> {
      if (
        !backLifecycle.accepts(generation) || isFinishing() || isDestroyed()
      ) {
        return;
      }
      if (!exitCandidate) {
        gestureBackToExit.reset();
      } else if (gestureBackToExit.shouldExit(pressedAt)) {
        finish();
      } else {
        Toast.makeText(
          this,
          "Press back again to exit",
          Toast.LENGTH_SHORT
        ).show();
      }
    });
  }
}
