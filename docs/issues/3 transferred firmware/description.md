# Accept transferred gadget firmware during item validation

## Problem

Firmware can be transferred between gadget types in the game. A transferred part may retain a reference to its original gadget's part pool in the item serial. The editor can flag the item as invalid because that pool is normally associated with a different gadget type.

For example, a grenade with transferred firmware from a heavy weapon's gadget pool can be reported as having a part from an unsupported category, even though the firmware transfer is valid.

## Expected behavior

Accept firmware from the supported gadget pools on heavy weapons, grenades, shields, repkits, enhancements, and class mods. Continue rejecting unrelated parts from foreign pools and do not extend this exception to ordinary weapons.

## Implementation and verification

- Add a validation rule for cross-pool firmware while retaining the existing allowed-pool rules for other slots.
- Test firmware transferred to a grenade from each supported gadget pool.
- Test that the exception is limited to gadget kinds and the firmware slot, and that a foreign rarity component remains invalid.

## Suggested follow-up comment

The fix was developed before the first quality-of-life batch and is recorded as version 1.0.3 in the changelog. The three firmware validation tests pass.
