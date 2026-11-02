/// Typed, user-mappable scan failure.
///
/// Failures carry stable codes and never include raw input or exception text.
sealed class ScanFailure implements Exception {
  const ScanFailure(this.code, this.message);

  final String code;
  final String message;

  @override
  String toString() => '$code: $message';
}

/// The input contained no scannable characters.
final class EmptyInputFailure extends ScanFailure {
  const EmptyInputFailure() : super('empty_input', 'No text to scan.');
}

/// The input exceeded the configured character limit.
final class InputTooLargeFailure extends ScanFailure {
  const InputTooLargeFailure({required this.length, required this.limit})
    : super(
        'input_too_large',
        'Input is $length characters; the limit is $limit.',
      );

  final int length;
  final int limit;
}
