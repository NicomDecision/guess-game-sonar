package ua.com.nicom.skyshield;

import static org.junit.Assert.assertFalse;
import static org.junit.Assert.assertTrue;

import org.junit.Test;

public final class BackLifecycleTest {

  @Test
  public void oldCallbacksRemainInvalidAfterPauseAndResume() {
    BackLifecycle lifecycle = new BackLifecycle();
    lifecycle.resume();
    long event = lifecycle.generation();
    assertTrue(lifecycle.accepts(event));
    lifecycle.pause();
    assertFalse(lifecycle.accepts(event));
    lifecycle.resume();
    assertFalse(lifecycle.accepts(event));
    assertTrue(lifecycle.accepts(lifecycle.generation()));
  }

  @Test
  public void callbacksFromDestroyedActivityCannotMatchReplacement() {
    BackLifecycle oldActivity = new BackLifecycle();
    oldActivity.resume();
    long event = oldActivity.generation();
    BackLifecycle replacement = new BackLifecycle();
    replacement.resume();
    assertFalse(replacement.accepts(event));
  }
}
