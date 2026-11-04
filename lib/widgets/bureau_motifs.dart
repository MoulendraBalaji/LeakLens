import 'package:flutter/material.dart';

import '../theme/neo_theme.dart';

/// Editorial section rule: a red tick, a mono label, then a hairline ink rule
/// running to the right edge. Used to open every section on a Bureau page.
class BureauSectionHeader extends StatelessWidget {
  const BureauSectionHeader({
    super.key,
    required this.label,
    this.trailing,
    this.padding = const EdgeInsets.only(bottom: 10),
  });

  final String label;
  final Widget? trailing;
  final EdgeInsetsGeometry padding;

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);
    return Padding(
      padding: padding,
      child: Row(
        children: [
          Container(width: 10, height: 2, color: c.red),
          const SizedBox(width: 8),
          Flexible(
            child: Text(
              label.toUpperCase(),
              maxLines: 1,
              overflow: TextOverflow.ellipsis,
              style: NeoTheme.fontMono(
                fontSize: 10,
                fontWeight: FontWeight.w800,
                color: c.textSecondary,
                letterSpacing: 1.4,
              ),
            ),
          ),
          const SizedBox(width: 10),
          Expanded(child: Container(height: 1, color: c.border)),
          if (trailing != null) ...[const SizedBox(width: 10), trailing!],
        ],
      ),
    );
  }
}

/// A paper sheet: hairline ink border, hard offset shadow, square corners, and
/// an optional tinted header strip. This is the base surface for every Bureau
/// panel, buffer well, and result docket.
class BureauPaper extends StatelessWidget {
  const BureauPaper({
    super.key,
    required this.child,
    this.header,
    this.color,
    this.margin,
  });

  final Widget child;
  final Widget? header;
  final Color? color;
  final EdgeInsetsGeometry? margin;

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);
    return Container(
      margin: margin,
      decoration: BoxDecoration(
        color: color ?? c.surface,
        border: Border.all(color: c.border, width: 1),
        boxShadow: [NeoTheme.hardShadow(c.shadow)],
      ),
      child: Column(
        crossAxisAlignment: CrossAxisAlignment.stretch,
        mainAxisSize: MainAxisSize.min,
        children: [
          if (header != null)
            Container(
              padding: const EdgeInsets.symmetric(horizontal: 14, vertical: 9),
              decoration: BoxDecoration(
                color: c.surfaceAlt,
                border: Border(bottom: BorderSide(color: c.border, width: 1)),
              ),
              child: header,
            ),
          child,
        ],
      ),
    );
  }
}

/// A rubber-stamp mark: square corners, heavy mono uppercase, ink border.
class BureauStamp extends StatelessWidget {
  const BureauStamp({
    super.key,
    required this.label,
    required this.color,
    this.icon,
    this.fontSize = 10,
  });

  final String label;
  final Color color;
  final IconData? icon;
  final double fontSize;

  @override
  Widget build(BuildContext context) {
    return Container(
      padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
      decoration: BoxDecoration(border: Border.all(color: color, width: 1.2)),
      child: Row(
        mainAxisSize: MainAxisSize.min,
        children: [
          if (icon != null) ...[
            Icon(icon, size: fontSize + 2, color: color),
            const SizedBox(width: 4),
          ],
          Text(
            label.toUpperCase(),
            style: NeoTheme.fontMono(
              fontSize: fontSize,
              fontWeight: FontWeight.w800,
              color: color,
              letterSpacing: 1,
            ),
          ),
        ],
      ),
    );
  }
}

/// A perforation-style rule: a thin ink line broken by evenly spaced ticks.
class BureauPerforation extends StatelessWidget {
  const BureauPerforation({super.key, this.color});

  final Color? color;

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);
    final ink = color ?? c.border;
    return LayoutBuilder(
      builder: (context, constraints) {
        final width = constraints.maxWidth.isFinite
            ? constraints.maxWidth
            : MediaQuery.sizeOf(context).width;
        final count = (width / 8).floor().clamp(1, 400);
        return Row(
          children: List<Widget>.generate(
            count,
            (index) => Expanded(
              child: Container(
                height: 1,
                margin: const EdgeInsets.symmetric(horizontal: 2),
                color: index.isEven ? ink : Colors.transparent,
              ),
            ),
          ),
        );
      },
    );
  }
}
