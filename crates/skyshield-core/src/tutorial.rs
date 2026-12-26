#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TutorialStep {
  Objective,
  Radar,
  Attempts,
  Countdown,
  Range,
  Options,
  Mechanic,
  Destroy,
  Completed,
}

impl TutorialStep {
  pub fn is_practical(self) -> bool {
    matches!(self, Self::Destroy)
  }

  pub fn next_info(self) -> Option<Self> {
    match self {
      Self::Objective => Some(Self::Radar),
      Self::Radar => Some(Self::Attempts),
      Self::Attempts => Some(Self::Countdown),
      Self::Countdown => Some(Self::Range),
      Self::Range => Some(Self::Options),
      Self::Options => Some(Self::Mechanic),
      Self::Mechanic => Some(Self::Destroy),
      Self::Destroy | Self::Completed => None,
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn info_steps_advance_in_order_to_the_practical_step() {
    let mut step = TutorialStep::Objective;
    let mut seen = vec![step];
    while let Some(next) = step.next_info() {
      step = next;
      seen.push(step);
    }
    assert_eq!(
      seen,
      vec![
        TutorialStep::Objective,
        TutorialStep::Radar,
        TutorialStep::Attempts,
        TutorialStep::Countdown,
        TutorialStep::Range,
        TutorialStep::Options,
        TutorialStep::Mechanic,
        TutorialStep::Destroy,
      ]
    );
    assert!(TutorialStep::Destroy.is_practical());
    assert!(!TutorialStep::Mechanic.is_practical());
  }
}
