import 'dart:math' as math;

import 'package:flutter/material.dart';

/// The LeakLens registry mark: an aperture/lens with a redaction bar stamped
/// across it.
///
/// This is the in-app vector twin of `tool/generate_brand_assets.py`, which
/// produces the launcher, splash, and store assets. Both use the same 1024-unit
/// geometry so the mark on the masthead matches the installed icon.
class LeakLensMark extends StatelessWidget {
  const LeakLensMark({
    super.key,
    this.size = 36,
    this.ink,
    this.accent,
    this.semanticLabel,
  });

  /// Square edge length in logical pixels.
  final double size;

  /// Ring, spoke, and bar outline colour. Defaults to the current ink.
  final Color? ink;

  /// Inner ring and redaction bar fill. Defaults to the Bureau redaction red.
  final Color? accent;

  /// Optional accessibility label. When null the mark is treated as decorative.
  final String? semanticLabel;

  @override
  Widget build(BuildContext context) {
    final painter = CustomPaint(
      size: Size.square(size),
      painter: _LeakLensMarkPainter(
        ink: ink ?? Theme.of(context).colorScheme.onSurface,
        accent: accent ?? Theme.of(context).colorScheme.error,
      ),
    );

    if (semanticLabel == null) {
      return ExcludeSemantics(child: painter);
    }
    return Semantics(image: true, label: semanticLabel, child: painter);
  }
}

/// Brand geometry in a 1024 x 1024 design space.
class _LeakLensMarkPainter extends CustomPainter {
  const _LeakLensMarkPainter({required this.ink, required this.accent});

  final Color ink;
  final Color accent;

  static const double _design = 1024;
  static const double _center = 512;
  static const double _outerRadius = 330;
  static const double _outerWidth = 44;
  static const double _innerRadius = 178;
  static const double _innerWidth = 26;
  static const double _spokeInner = 196;
  static const double _spokeOuter = 312;
  static const double _spokeWidth = 24;
  static const double _barLeft = 150;
  static const double _barTop = 470;
  static const double _barRight = 874;
  static const double _barBottom = 554;
  static const double _barStroke = 20;
  static const List<double> _spokeAngles = <double>[30, 90, 150, 210, 270, 330];

  @override
  void paint(Canvas canvas, Size size) {
    final unit = size.shortestSide / _design;
    final center = Offset(size.width / 2, size.height / 2);

    Offset point(double angle, double radius) {
      final radians = angle * math.pi / 180;
      return center +
          Offset(
            math.cos(radians) * radius * unit,
            math.sin(radians) * radius * unit,
          );
    }

    final inkPaint = Paint()
      ..color = ink
      ..style = PaintingStyle.stroke
      ..strokeWidth = _spokeWidth * unit
      ..strokeCap = StrokeCap.square;

    for (final angle in _spokeAngles) {
      canvas.drawLine(
        point(angle, _spokeInner),
        point(angle, _spokeOuter),
        inkPaint,
      );
    }

    canvas.drawCircle(
      center,
      _outerRadius * unit,
      Paint()
        ..color = ink
        ..style = PaintingStyle.stroke
        ..strokeWidth = _outerWidth * unit,
    );
    canvas.drawCircle(
      center,
      _innerRadius * unit,
      Paint()
        ..color = accent
        ..style = PaintingStyle.stroke
        ..strokeWidth = _innerWidth * unit,
    );

    final bar = Rect.fromLTRB(
      center.dx + (_barLeft - _center) * unit,
      center.dy + (_barTop - _center) * unit,
      center.dx + (_barRight - _center) * unit,
      center.dy + (_barBottom - _center) * unit,
    );
    canvas.drawRect(bar, Paint()..color = accent);
    canvas.drawRect(
      bar,
      Paint()
        ..color = ink
        ..style = PaintingStyle.stroke
        ..strokeWidth = _barStroke * unit,
    );
  }

  @override
  bool shouldRepaint(_LeakLensMarkPainter oldDelegate) {
    return oldDelegate.ink != ink || oldDelegate.accent != accent;
  }
}
