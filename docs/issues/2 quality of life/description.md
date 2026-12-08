# More quality of life improvements

## Summary

Make it easier to navigate inventory, copy and transfer weapons, and notice unsaved changes while switching between character saves.

## Improvements

- **Confirm serial copies.** Show a brief, bold “Serial code copied!” tooltip after using the copy icon beside an item name.
- **Warn before adding a duplicate weapon.** When a matching weapon roll is already in the destination backpack or bank, offer **Overwrite**, **Add anyway**, and **Cancel**. A difference in level alone still counts as a match. Overwrite replaces the first matching slot, which is identified in the prompt.
- **Make unsaved changes harder to miss.** Highlight the Save button in dark red when a character or profile has unsaved changes. Give the unsaved-changes prompt a matching red title bar and border.
- **Navigate inventory with the arrow keys.** After clicking an item in the Backpack or Bank, use Up and Down to move through the visible items. The list scrolls to follow the selection, and keyboard focus stays on the selected item.

## Testing

- Copy an item serial and check that the confirmation appears briefly.
- Add a weapon already present in the destination, including a copy at a different level. Check Overwrite, Add anyway, and Cancel; also check that a different roll does not trigger the warning.
- Edit a save and check the Save button and the unsaved-changes prompt when switching characters.
- Navigate Backpack and Bank items with the arrow keys, including with a filter applied, and check that selection, focus, and scrolling stay together.

## Suggested follow-up comment

Implemented in the associated commit. The duplicate comparison test passes, and the 1.0.14 release build compiled successfully. The arrow-key focus adjustment was tested interactively.
