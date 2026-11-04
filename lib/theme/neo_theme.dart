import 'package:flutter/material.dart';

/// THE REDACTION BUREAU design system.
///
/// LeakLens is presented as a records office, not a cyberpunk console: warm
/// paper, ink rules, rubber stamps, file tabs, and typewriter data. The colour
/// token names are historical (`cyan`, `green`, …) but their values are the
/// Bureau ink set. Keeping the names avoids a risky rename across every widget
/// while the palette itself is authoritative.
@immutable
class NeoColors extends ThemeExtension<NeoColors> {
  /// Paper / desk colour behind everything.
  final Color background;

  /// Sheet colour for cards and panels.
  final Color surface;

  /// Tinted sheet for headers, wells, and secondary panels.
  final Color surfaceAlt;

  /// Ink rule colour for 1px borders.
  final Color border;

  /// Offset shadow colour (ink, never a glow).
  final Color shadow;

  /// Highest-contrast ink, used for headings and stamps.
  final Color textBright;

  /// Body ink.
  final Color textPrimary;

  /// Secondary ink for captions and metadata.
  final Color textSecondary;

  /// Faint ink for placeholders and disabled controls.
  final Color textMuted;

  /// Mustard annotation ink.
  final Color yellow;

  /// Bureau filing blue (legacy name: cyan).
  final Color cyan;

  /// File green, used for safe/redacted confirmations.
  final Color green;

  /// Redaction red, used for HIGH severity and destructive actions.
  final Color red;

  /// Amber case-note ink.
  final Color orange;

  /// Secondary filing blue.
  final Color blue;

  /// Registry violet.
  final Color magenta;

  final bool isDark;

  const NeoColors({
    required this.background,
    required this.surface,
    required this.surfaceAlt,
    required this.border,
    required this.shadow,
    required this.textBright,
    required this.textPrimary,
    required this.textSecondary,
    required this.textMuted,
    required this.yellow,
    required this.cyan,
    required this.green,
    required this.red,
    required this.orange,
    required this.blue,
    required this.magenta,
    required this.isDark,
  });

  /// READING ROOM — aged paper, black ink, stamped red.
  static const NeoColors light = NeoColors(
    background: Color(0xFFF2EBDD),
    surface: Color(0xFFFAF5E9),
    surfaceAlt: Color(0xFFE7DDC9),
    border: Color(0xFFB7A88C),
    shadow: Color(0x2E241C12),
    textBright: Color(0xFF16120C),
    textPrimary: Color(0xFF2A231A),
    textSecondary: Color(0xFF5E5343),
    textMuted: Color(0xFF8B7F6B),
    yellow: Color(0xFF9A6B14),
    cyan: Color(0xFF33566F),
    green: Color(0xFF3E6B4F),
    red: Color(0xFFA32A20),
    orange: Color(0xFFA85A1F),
    blue: Color(0xFF2F4E6B),
    magenta: Color(0xFF6D3355),
    isDark: false,
  );

  /// NIGHT ARCHIVE — the same records office after hours.
  static const NeoColors dark = NeoColors(
    background: Color(0xFF14110D),
    surface: Color(0xFF1D1913),
    surfaceAlt: Color(0xFF272117),
    border: Color(0xFF433A2C),
    shadow: Color(0x66000000),
    textBright: Color(0xFFF6EEDC),
    textPrimary: Color(0xFFE3D8C3),
    textSecondary: Color(0xFFB5A78F),
    textMuted: Color(0xFF857A66),
    yellow: Color(0xFFD3A34A),
    cyan: Color(0xFF8FAFCC),
    green: Color(0xFF87AE90),
    red: Color(0xFFD96153),
    orange: Color(0xFFD08A4E),
    blue: Color(0xFF8FAFCC),
    magenta: Color(0xFFC08AA8),
    isDark: true,
  );

  static NeoColors of(BuildContext context) =>
      Theme.of(context).extension<NeoColors>() ?? light;

  @override
  NeoColors copyWith({
    Color? background,
    Color? surface,
    Color? surfaceAlt,
    Color? border,
    Color? shadow,
    Color? textBright,
    Color? textPrimary,
    Color? textSecondary,
    Color? textMuted,
    Color? yellow,
    Color? cyan,
    Color? green,
    Color? red,
    Color? orange,
    Color? blue,
    Color? magenta,
    bool? isDark,
  }) {
    return NeoColors(
      background: background ?? this.background,
      surface: surface ?? this.surface,
      surfaceAlt: surfaceAlt ?? this.surfaceAlt,
      border: border ?? this.border,
      shadow: shadow ?? this.shadow,
      textBright: textBright ?? this.textBright,
      textPrimary: textPrimary ?? this.textPrimary,
      textSecondary: textSecondary ?? this.textSecondary,
      textMuted: textMuted ?? this.textMuted,
      yellow: yellow ?? this.yellow,
      cyan: cyan ?? this.cyan,
      green: green ?? this.green,
      red: red ?? this.red,
      orange: orange ?? this.orange,
      blue: blue ?? this.blue,
      magenta: magenta ?? this.magenta,
      isDark: isDark ?? this.isDark,
    );
  }

  @override
  NeoColors lerp(ThemeExtension<NeoColors>? other, double t) {
    if (other is! NeoColors) return this;
    return NeoColors(
      background: Color.lerp(background, other.background, t)!,
      surface: Color.lerp(surface, other.surface, t)!,
      surfaceAlt: Color.lerp(surfaceAlt, other.surfaceAlt, t)!,
      border: Color.lerp(border, other.border, t)!,
      shadow: Color.lerp(shadow, other.shadow, t)!,
      textBright: Color.lerp(textBright, other.textBright, t)!,
      textPrimary: Color.lerp(textPrimary, other.textPrimary, t)!,
      textSecondary: Color.lerp(textSecondary, other.textSecondary, t)!,
      textMuted: Color.lerp(textMuted, other.textMuted, t)!,
      yellow: Color.lerp(yellow, other.yellow, t)!,
      cyan: Color.lerp(cyan, other.cyan, t)!,
      green: Color.lerp(green, other.green, t)!,
      red: Color.lerp(red, other.red, t)!,
      orange: Color.lerp(orange, other.orange, t)!,
      blue: Color.lerp(blue, other.blue, t)!,
      magenta: Color.lerp(magenta, other.magenta, t)!,
      isDark: isDark,
    );
  }
}

/// Bureau tokens and shared widgets.
class NeoTheme {
  NeoTheme._();

  /// Hairline ink rule.
  static const double borderWidth = 1;

  /// Sheet corner radius. The Bureau does not use squircles.
  static const double radius = 3;
  static const double innerRadius = 2;

  /// Stamp chip radius.
  static const double pillRadius = 2;

  /// Hard offset used for paper-stack shadows.
  static const Offset hardOffset = Offset(3, 3);
  static const Offset hardOffsetLg = Offset(4, 4);

  /// Typewriter display family. Resolves to the platform serif; the fallbacks
  /// keep the editorial voice on Android, iOS, and desktop without bundling
  /// font binaries or allowing runtime font fetches.
  static const String displayFamily = 'serif';
  static const List<String> displayFallback = <String>[
    'Georgia',
    'Times New Roman',
    'Noto Serif',
  ];

  /// Data / code family.
  static const String monoFamily = 'monospace';
  static const List<String> monoFallback = <String>[
    'Courier New',
    'Courier',
    'Roboto Mono',
  ];

  /// Legacy palette strip retained for any decorative use.
  static const List<Color> multiColorGradient = [
    Color(0xFF33566F),
    Color(0xFF3E6B4F),
    Color(0xFF9A6B14),
    Color(0xFFA85A1F),
    Color(0xFFA32A20),
  ];

  /// Editorial serif for statements and docket titles.
  static TextStyle fontDisplay({
    double? fontSize,
    FontWeight? fontWeight,
    Color? color,
    double? height,
    double? letterSpacing,
    FontStyle? fontStyle,
  }) {
    return TextStyle(
      fontFamily: displayFamily,
      fontFamilyFallback: displayFallback,
      fontSize: fontSize,
      fontWeight: fontWeight ?? FontWeight.w700,
      color: color,
      height: height,
      letterSpacing: letterSpacing ?? 0,
      fontStyle: fontStyle,
    );
  }

  /// Primary UI sans (platform default).
  static TextStyle fontSans({
    double? fontSize,
    FontWeight? fontWeight,
    Color? color,
    double? height,
    double? letterSpacing,
    FontStyle? fontStyle,
  }) {
    return TextStyle(
      fontSize: fontSize,
      fontWeight: fontWeight,
      color: color,
      height: height,
      letterSpacing: letterSpacing,
      fontStyle: fontStyle,
    );
  }

  /// Typewriter face for code, tokens, labels, and data.
  static TextStyle fontMono({
    double? fontSize,
    FontWeight? fontWeight,
    Color? color,
    double? height,
    double? letterSpacing,
    FontStyle? fontStyle,
  }) {
    return TextStyle(
      fontFamily: monoFamily,
      fontFamilyFallback: monoFallback,
      fontSize: fontSize,
      fontWeight: fontWeight,
      color: color,
      height: height,
      letterSpacing: letterSpacing,
      fontStyle: fontStyle,
    );
  }

  /// Hard paper-stack shadow: an offset block of ink, never a glow.
  static BoxShadow hardShadow(Color color, {Offset offset = hardOffset}) {
    return BoxShadow(
      color: color.withValues(alpha: 0.22),
      offset: offset,
      blurRadius: 0,
      spreadRadius: 0,
    );
  }

  /// Flat sheet decoration with an ink rule and optional offset stack.
  static BoxDecoration slab(
    BuildContext context, {
    Color? color,
    double radius = radius,
    bool raised = true,
    Offset offset = hardOffset,
    Color? borderColor,
    double width = borderWidth,
  }) {
    final c = NeoColors.of(context);
    return BoxDecoration(
      color: color ?? c.surface,
      borderRadius: BorderRadius.circular(radius),
      border: Border.all(color: borderColor ?? c.border, width: width),
      boxShadow: [if (raised) hardShadow(c.shadow, offset: offset)],
    );
  }

  /// Rubber-stamp chip: square corners, mono uppercase, 1px ink border.
  static Widget sticker(
    BuildContext context, {
    required String text,
    Color? color,
    Color? fg,
    IconData? icon,
    double fontSize = 11,
    bool mono = false,
    VoidCallback? onTap,
    EdgeInsets padding = const EdgeInsets.symmetric(
      horizontal: 10,
      vertical: 5,
    ),
  }) {
    final c = NeoColors.of(context);
    final accent = color ?? c.cyan;
    final ink = fg ?? accent;

    final content = Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        if (icon != null) ...[
          Icon(icon, size: fontSize + 2, color: ink),
          const SizedBox(width: 5),
        ],
        Flexible(
          child: Text(
            mono ? text : text.toUpperCase(),
            maxLines: 2,
            overflow: TextOverflow.ellipsis,
            style: (mono ? fontMono : fontMono)(
              fontSize: fontSize,
              fontWeight: FontWeight.w700,
              color: ink,
              letterSpacing: 0.8,
            ),
          ),
        ),
      ],
    );

    final chip = Container(
      padding: padding,
      decoration: BoxDecoration(
        color: accent.withValues(alpha: c.isDark ? 0.12 : 0.07),
        borderRadius: BorderRadius.circular(pillRadius),
        border: Border.all(color: accent.withValues(alpha: 0.55), width: 1),
      ),
      child: content,
    );

    if (onTap == null) return chip;
    return GestureDetector(
      behavior: HitTestBehavior.opaque,
      onTap: onTap,
      child: chip,
    );
  }

  static ThemeData get darkTheme => _buildTheme(NeoColors.dark);
  static ThemeData get lightTheme => _buildTheme(NeoColors.light);

  static ThemeData _buildTheme(NeoColors c) {
    final base = ThemeData(
      brightness: c.isDark ? Brightness.dark : Brightness.light,
    ).textTheme;

    final body = fontSans(color: c.textPrimary, height: 1.5);
    final title = fontDisplay(color: c.textBright);

    final colorScheme = c.isDark
        ? ColorScheme.dark(
            primary: c.red,
            secondary: c.cyan,
            surface: c.surface,
            error: c.red,
            onPrimary: c.surface,
            onSecondary: c.surface,
            onSurface: c.textPrimary,
            onError: c.surface,
          )
        : ColorScheme.light(
            primary: c.red,
            secondary: c.cyan,
            surface: c.surface,
            error: c.red,
            onPrimary: c.surface,
            onSecondary: c.surface,
            onSurface: c.textPrimary,
            onError: c.surface,
          );

    return ThemeData(
      useMaterial3: true,
      brightness: c.isDark ? Brightness.dark : Brightness.light,
      scaffoldBackgroundColor: c.background,
      extensions: [c],
      colorScheme: colorScheme,
      textTheme: base.copyWith(
        displayLarge: title.copyWith(fontSize: 34, height: 1.05),
        displayMedium: title.copyWith(fontSize: 28, height: 1.1),
        headlineMedium: title.copyWith(fontSize: 22),
        titleLarge: title.copyWith(fontSize: 18),
        titleMedium: body.copyWith(
          fontSize: 15,
          fontWeight: FontWeight.w700,
          color: c.textBright,
        ),
        bodyLarge: body.copyWith(fontSize: 14),
        bodyMedium: body.copyWith(fontSize: 13, color: c.textSecondary),
        bodySmall: body.copyWith(fontSize: 12, color: c.textMuted),
        labelLarge: fontMono(
          fontSize: 11,
          fontWeight: FontWeight.w700,
          color: c.textBright,
          letterSpacing: 0.8,
        ),
        labelMedium: fontMono(
          fontSize: 10,
          fontWeight: FontWeight.w600,
          color: c.textSecondary,
          letterSpacing: 0.8,
        ),
      ),
      appBarTheme: AppBarTheme(
        backgroundColor: c.background,
        surfaceTintColor: Colors.transparent,
        elevation: 0,
        centerTitle: false,
        iconTheme: IconThemeData(color: c.textBright),
      ),
      cardTheme: CardThemeData(
        color: c.surface,
        elevation: 0,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(radius),
          side: BorderSide(color: c.border, width: borderWidth),
        ),
      ),
      dividerTheme: DividerThemeData(color: c.border, thickness: 1, space: 1),
      snackBarTheme: SnackBarThemeData(
        behavior: SnackBarBehavior.floating,
        backgroundColor: c.surfaceAlt,
        elevation: 0,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(radius),
          side: BorderSide(color: c.border, width: 1),
        ),
        contentTextStyle: fontSans(fontSize: 13, color: c.textBright),
      ),
      chipTheme: ChipThemeData(
        backgroundColor: c.surfaceAlt,
        labelStyle: fontMono(
          fontSize: 10,
          color: c.textBright,
          fontWeight: FontWeight.w700,
          letterSpacing: 0.6,
        ),
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(pillRadius),
          side: BorderSide(color: c.border, width: 1),
        ),
        padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 3),
      ),
      inputDecorationTheme: InputDecorationTheme(
        filled: true,
        fillColor: c.surface,
        hintStyle: fontMono(fontSize: 12, color: c.textMuted),
        contentPadding: const EdgeInsets.all(16),
        border: OutlineInputBorder(
          borderRadius: BorderRadius.circular(radius),
          borderSide: BorderSide(color: c.border, width: borderWidth),
        ),
        enabledBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(radius),
          borderSide: BorderSide(color: c.border, width: borderWidth),
        ),
        focusedBorder: OutlineInputBorder(
          borderRadius: BorderRadius.circular(radius),
          borderSide: BorderSide(color: c.cyan, width: 1.4),
        ),
      ),
      popupMenuTheme: PopupMenuThemeData(
        color: c.surface,
        elevation: 0,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(radius),
          side: BorderSide(color: c.border, width: 1),
        ),
        textStyle: fontSans(fontSize: 13, color: c.textBright),
      ),
      dialogTheme: DialogThemeData(
        backgroundColor: c.surface,
        shape: RoundedRectangleBorder(
          borderRadius: BorderRadius.circular(radius),
          side: BorderSide(color: c.border, width: 1),
        ),
      ),
    );
  }
}
