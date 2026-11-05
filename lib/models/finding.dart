import 'package:flutter/material.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

import '../theme/neo_theme.dart';

// The engine owns the immutable data model. The app only adds presentation
// concerns, so there is exactly one definition of Finding and Severity.
export 'package:leaklens_engine/leaklens_engine.dart'
    show Finding, RuleFailure, ScanResult, ScanSource, Severity;

/// Presentation-only mapping for engine severities.
///
/// Kept out of the engine so it stays free of Flutter imports. Colours are
/// resolved from [NeoColors] rather than hard-coded, so severity accents follow
/// the active READING ROOM / NIGHT ARCHIVE palette.
extension SeverityPresentation on Severity {
  Color colorFor(NeoColors colors) {
    switch (this) {
      case Severity.high:
        return colors.red;
      case Severity.medium:
        return colors.yellow;
      case Severity.low:
        return colors.cyan;
    }
  }

  Color backgroundColorFor(NeoColors colors) {
    return colorFor(colors).withValues(alpha: colors.isDark ? 0.18 : 0.10);
  }

  IconData get icon {
    switch (this) {
      case Severity.high:
        return Icons.dangerous_rounded;
      case Severity.medium:
        return Icons.warning_amber_rounded;
      case Severity.low:
        return Icons.info_outline_rounded;
    }
  }
}
