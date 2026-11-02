/// Precomputed line boundaries for a document.
///
/// Built once per scan so line lookup is O(log n) instead of O(n) per finding.
/// Handles `\n`, `\r\n`, and lone `\r`.
final class LineIndex {
  LineIndex._(this._text, this._starts, this._ends);

  /// Builds an index for [text].
  factory LineIndex.from(String text) {
    final starts = <int>[0];
    final ends = <int>[];

    for (var i = 0; i < text.length; i++) {
      final unit = text.codeUnitAt(i);
      if (unit == 0x0A) {
        var end = i;
        if (end > 0 && text.codeUnitAt(end - 1) == 0x0D) {
          end--;
        }
        ends.add(end);
        starts.add(i + 1);
      } else if (unit == 0x0D) {
        final next = i + 1;
        if (next < text.length && text.codeUnitAt(next) == 0x0A) {
          continue;
        }
        ends.add(i);
        starts.add(i + 1);
      }
    }

    ends.add(text.length);
    return LineIndex._(
      text,
      List<int>.unmodifiable(starts),
      List<int>.unmodifiable(ends),
    );
  }

  final String _text;
  final List<int> _starts;
  final List<int> _ends;

  int get lineCount => _starts.length;

  /// Returns the 1-based line number containing [offset].
  int lineNumberAt(int offset) {
    final target = offset.clamp(0, _text.length);
    var low = 0;
    var high = _starts.length - 1;
    while (low <= high) {
      final mid = (low + high) >> 1;
      if (_starts[mid] <= target) {
        low = mid + 1;
      } else {
        high = mid - 1;
      }
    }
    return (high + 1).clamp(1, _starts.length);
  }

  /// Returns the 1-based line [lineNumber] without its line terminator.
  String line(int lineNumber) {
    if (lineNumber < 1 || lineNumber > _starts.length) {
      return '';
    }
    final index = lineNumber - 1;
    return _text.substring(_starts[index], _ends[index]);
  }

  /// Returns the UTF-16 start offset of 1-based [lineNumber].
  int lineStart(int lineNumber) {
    if (lineNumber < 1 || lineNumber > _starts.length) {
      return 0;
    }
    return _starts[lineNumber - 1];
  }

  /// Returns the UTF-16 end offset (excluding terminator) of 1-based
  /// [lineNumber].
  int lineEnd(int lineNumber) {
    if (lineNumber < 1 || lineNumber > _ends.length) {
      return _text.length;
    }
    return _ends[lineNumber - 1];
  }
}
