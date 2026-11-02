/// LeakLens detection engine.
///
/// This package is intentionally free of Flutter, platform channels, file I/O,
/// and network access. It can therefore run inside a background isolate and be
/// tested with plain `dart test`.
library;

export 'src/engine.dart';
export 'src/entropy.dart';
export 'src/finding.dart';
export 'src/line_index.dart';
export 'src/redaction.dart';
export 'src/rules/builtin_rules.dart';
export 'src/rules/rule.dart';
export 'src/scan_failure.dart';
export 'src/scan_request.dart';
export 'src/scan_result.dart';
export 'src/secret_value.dart';
export 'src/severity.dart';
