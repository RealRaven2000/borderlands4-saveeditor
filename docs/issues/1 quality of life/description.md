# Quality of life improvements

## Summary

Make the editor smoother to use when browsing, comparing, and managing items across character saves. These changes keep the relevant page and item in view, put common actions where they are easy to spot, and make item locations easier to identify.

## User-facing improvements

- **Keep the selected page when opening another save.** When moving between character saves, the editor returns to the same page, so a user comparing backpacks does not have to navigate back each time.
- **Remember the selected item for each save and inventory page during the session.** Backpack, Bank, and Lost Loot selections remain independent. Returning to a save restores its previous item, making side-by-side comparison of similar gear feel continuous. This is session-only and does not change save files.
- **Copy an item's serial code from its heading.** A copy icon beside the item name puts the action where the item is identified and gives quick access to the clipboard without scrolling to the serial-code controls.
- **Show bank slot numbers in the item list.** Slot numbers make it quicker to locate an item mentioned by a validation warning or when checking a specific bank entry.
- **Equip or unequip from the item detail heading.** A color-coded button sits beside the item's equipment status (or level and element details when unequipped). Its label reflects the current state, and the selection stays on the item after toggling so it can be inspected or toggled again without losing context.

## Motivation

These refinements reduce repeated navigation and scrolling during common item-management tasks. They make it easier to compare gear across saves, copy codes for sharing or troubleshooting, locate flagged bank entries, and adjust loadouts while keeping the selected item's details visible.
