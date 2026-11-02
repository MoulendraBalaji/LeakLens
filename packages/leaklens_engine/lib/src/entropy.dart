import 'dart:math' as math;

/// Calculates the Shannon entropy of [input] in bits per symbol.
///
/// Operates on Unicode scalar values so astral-plane characters are counted
/// once, not as two UTF-16 code units.
double shannonEntropy(String input) {
  if (input.isEmpty) {
    return 0;
  }

  final counts = <int, int>{};
  var total = 0;
  for (final rune in input.runes) {
    counts[rune] = (counts[rune] ?? 0) + 1;
    total++;
  }

  final length = total.toDouble();
  var entropy = 0.0;
  for (final count in counts.values) {
    final probability = count / length;
    entropy -= probability * (math.log(probability) / math.ln2);
  }
  return entropy;
}

/// Shannon entropy normalised by the maximum possible entropy for the number
/// of distinct symbols present. Returns a value in `[0, 1]`.
double normalizedEntropy(String input) {
  final distinct = input.runes.toSet().length;
  if (distinct <= 1) {
    return 0;
  }
  final maximum = math.log(distinct) / math.ln2;
  return shannonEntropy(input) / maximum;
}
