package ua.com.nicom.skyshield;

import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public final class GestureBackToExitTest {

  @Test
  public void firstGestureDoesNotExit() {
    assertFalse(new GestureBackToExit().shouldExit(1_000));
  }

  @Test
  public void secondGestureWithinTwoSecondsExits() {
    GestureBackToExit gestureBackToExit = new GestureBackToExit();
    assertFalse(gestureBackToExit.shouldExit(1_000));
    assertTrue(gestureBackToExit.shouldExit(2_999));
  }

  @Test
  public void delayedProcessingUsesTheOriginalPressTimes() {
    GestureBackToExit closePresses = new GestureBackToExit();
    assertFalse(closePresses.shouldExit(1_000));
    // Processing can occur more than two seconds later than the first response.
    assertTrue(closePresses.shouldExit(2_500));

    GestureBackToExit distantPresses = new GestureBackToExit();
    assertFalse(distantPresses.shouldExit(1_000));
    assertFalse(distantPresses.shouldExit(3_500));
  }

  @Test
  public void anOutOfOrderPressDoesNotConfirmExit() {
    GestureBackToExit gestureBackToExit = new GestureBackToExit();
    assertFalse(gestureBackToExit.shouldExit(2_000));
    assertFalse(gestureBackToExit.shouldExit(1_000));
  }

  @Test
  public void resetRequiresTwoNewPresses() {
    GestureBackToExit gestureBackToExit = new GestureBackToExit();
    assertFalse(gestureBackToExit.shouldExit(1_000));
    gestureBackToExit.reset();
    assertFalse(gestureBackToExit.shouldExit(1_500));
    assertTrue(gestureBackToExit.shouldExit(2_000));
  }

  @Test
  public void secondGestureAfterTwoSecondsStartsNewConfirmation() {
    GestureBackToExit gestureBackToExit = new GestureBackToExit();
    assertFalse(gestureBackToExit.shouldExit(1_000));
    assertFalse(gestureBackToExit.shouldExit(3_000));
  }
}
