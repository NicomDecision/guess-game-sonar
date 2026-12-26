package ua.com.nicom.skyshield;

final class GestureBackToExit {

  private static final long CONFIRM_INTERVAL_MS = 2_000;
  private long lastBackPress = -1;

  void reset() {
    lastBackPress = -1;
  }

  boolean shouldExit(long pressedAt) {
    boolean shouldExit =
      lastBackPress >= 0 &&
      pressedAt >= lastBackPress &&
      pressedAt - lastBackPress < CONFIRM_INTERVAL_MS;
    lastBackPress = pressedAt;
    return shouldExit;
  }
}
