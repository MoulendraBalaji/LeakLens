import 'package:flutter/material.dart';
import 'package:leaklens_engine/leaklens_engine.dart';

// The engine owns the immutable data model. The app only adds presentation
// concerns, so there is exactly one definition of Finding and Severity.
export 'package:leaklens_engine/leaklens_engine.dart'
    show Finding, RuleFailure, ScanResult, ScanSource, Severity;

/// Presentation-only mapping for engine severities.
///
/// Kept out of the engine so it stays free of Flutter imports.
extension SeverityPresentation on Severity {
  Color get color {
    switch (this) {
      case Severity.high:
        return const Color(0xFFF43F5E);
      case Severity.medium:
        return const Color(0xFFF59E0B);
      case Severity.low:
        return const Color(0xFF38BDF8);
    }
  }

  Color get backgroundColor {
    switch (this) {
      case Severity.high:
        return const Color(0x26F43F5E);
      case Severity.medium:
        return const Color(0x26F59E0B);
      case Severity.low:
        return const Color(0x2638BDF8);
    }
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
