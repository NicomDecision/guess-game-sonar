package ua.com.nicom.skyshield;

import java.util.concurrent.atomic.AtomicLong;

final class BackLifecycle {

  private static final AtomicLong NEXT_GENERATION = new AtomicLong();
  private volatile long generation = NEXT_GENERATION.incrementAndGet();
  private volatile boolean resumed;

  void resume() {
    resumed = true;
  }

  void pause() {
    resumed = false;
    generation = NEXT_GENERATION.incrementAndGet();
  }

  long generation() {
    return generation;
  }

  boolean accepts(long eventGeneration) {
    return resumed && generation == eventGeneration;
  }
}
