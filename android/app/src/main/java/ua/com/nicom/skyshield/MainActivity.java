package ua.com.nicom.skyshield;

import android.app.NativeActivity;
import android.graphics.Color;
import android.os.Build;
import android.os.Bundle;
import android.os.SystemClock;
import android.os.VibrationEffect;
import android.os.Vibrator;
import android.view.View;
import android.view.Window;
import android.widget.Toast;
import android.window.OnBackInvokedCallback;
import android.window.OnBackInvokedDispatcher;

public final class MainActivity extends NativeActivity {

  private final GestureBackToExit gestureBackToExit = new GestureBackToExit();
  private OnBackInvokedCallback backCallback;

  @Override
  public void onCreate(Bundle savedInstanceState) {
    super.onCreate(savedInstanceState);
    enableEdgeToEdge();
    // API 33+ routes both the back gesture and the nav-bar button here.
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.TIRAMISU) {
      backCallback = this::confirmBackPress;
      getOnBackInvokedDispatcher().registerOnBackInvokedCallback(
        OnBackInvokedDispatcher.PRIORITY_DEFAULT,
        backCallback
      );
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

  private void confirmBackPress() {
    if (gestureBackToExit.shouldExit(SystemClock.elapsedRealtime())) {
      finish();
    } else {
      Toast.makeText(
        this,
        "Press back again to exit",
        Toast.LENGTH_SHORT
      ).show();
    }
  }
}
