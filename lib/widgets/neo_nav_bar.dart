import 'package:flutter/material.dart';
import 'package:flutter/services.dart';

import '../theme/neo_theme.dart';

/// Bottom file-tab rail.
///
/// The Bureau files its three workspaces as tabs on a registry rail: square
/// corners, numbered tabs, a red index rule on the active file, and a hairline
/// ink divider between files.
class NeoNavBar extends StatelessWidget {
  final int selectedIndex;
  final ValueChanged<int> onItemSelected;

  const NeoNavBar({
    super.key,
    required this.selectedIndex,
    required this.onItemSelected,
  });

  static const List<({String label, IconData icon})> _tabs = [
    (label: 'PASTE', icon: Icons.edit_note_rounded),
    (label: 'SCAN', icon: Icons.photo_camera_rounded),
    (label: 'RULES', icon: Icons.tune_rounded),
  ];

  @override
  Widget build(BuildContext context) {
    final c = NeoColors.of(context);

    return Container(
      decoration: BoxDecoration(
        color: c.surface,
        border: Border(top: BorderSide(color: c.border, width: 1)),
        boxShadow: [
          BoxShadow(
            color: c.shadow,
            blurRadius: 0,
            offset: const Offset(0, -2),
          ),
        ],
      ),
      child: Row(
        children: [
          for (var index = 0; index < _tabs.length; index++)
            Expanded(
              child: _buildTab(
                context,
                index: index,
                label: _tabs[index].label,
                icon: _tabs[index].icon,
              ),
            ),
        ],
      ),
    );
  }

  Widget _buildTab(
    BuildContext context, {
    required int index,
    required String label,
    required IconData icon,
  }) {
    final c = NeoColors.of(context);
    final isSelected = selectedIndex == index;

    return Semantics(
      button: true,
      selected: isSelected,
      label: label,
      child: GestureDetector(
        behavior: HitTestBehavior.opaque,
        onTap: () {
          if (!isSelected) {
            HapticFeedback.lightImpact();
            onItemSelected(index);
          }
        },
        child: AnimatedContainer(
          duration: const Duration(milliseconds: 160),
          curve: Curves.easeOutCubic,
          padding: const EdgeInsets.fromLTRB(10, 9, 10, 10),
          decoration: BoxDecoration(
            color: isSelected ? c.surface : c.surfaceAlt,
            border: Border(
              top: BorderSide(
                color: isSelected ? c.red : c.border,
                width: isSelected ? 3 : 1,
              ),
              right: index < _tabs.length - 1
                  ? BorderSide(color: c.border, width: 1)
                  : BorderSide.none,
            ),
          ),
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              Row(
                mainAxisSize: MainAxisSize.min,
                children: [
                  Text(
                    '0${index + 1}',
                    style: NeoTheme.fontMono(
                      fontSize: 8,
                      fontWeight: FontWeight.w700,
                      color: isSelected ? c.red : c.textMuted,
                      letterSpacing: 1,
                    ),
                  ),
                  const SizedBox(width: 6),
                  Icon(
                    icon,
                    size: 16,
                    color: isSelected ? c.red : c.textSecondary,
                  ),
                ],
              ),
              const SizedBox(height: 4),
              Text(
                label,
                maxLines: 1,
                overflow: TextOverflow.ellipsis,
                style: NeoTheme.fontMono(
                  fontSize: 10.5,
                  fontWeight: FontWeight.w800,
                  color: isSelected ? c.textBright : c.textSecondary,
                  letterSpacing: 1.2,
                ),
              ),
            ],
          ),
        ),
      ),
    );
  }
}
