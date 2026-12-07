# Edit basic ActiveItem information

Add an **Item information** section to the pose editor so mod authors can edit the text and rarity shown in game while tuning an item’s pose.

| Control | Top-level JSON field | Behavior |
| --- | --- | --- |
| Display name | `shortdescription` | Single-line input for the name shown in the item tooltip. Preserve Starbound formatting codes. |
| Description | `description` | Multiline input. Preserve line breaks, Unicode and formatting codes such as `^yellow;` and `^reset;`. |
| Rarity | `rarity` | Dropdown with Common, Uncommon, Rare and Legendary. Match existing values case-insensitively and keep the original spelling until the user chooses a different value. |

These controls edit the loaded item as a whole, so their values follow the item across stance changes. The item ID (`itemName`) stays outside the editable fields.

## Save and export

Reuse the existing edit history, save confirmation, optional backup and JSON patch export. Extend `collectEdits()` to emit changes at `/shortdescription`, `/description` and `/rarity` alongside any pose edits. Show these as item-level edits in the confirmation dialog.

Keep missing keys and any unrecognized rarity value intact when opening an item. An untouched blank input stays unset if the key was absent. Clearing an existing display name or description explicitly saves an empty string.

## Acceptance checks

- Open `at_ext_br1` or an equivalent fixture with a colored display name and a multiline description. Opening it and switching stances should produce no pending edits.
- Edit all three fields, switch stances, and verify that the changes persist. Check undo and redo.
- Save and reopen the item to verify the new values, including line breaks and color codes. Check that the original `itemName`, other fields and JSON comments are preserved.
- Type into the display name or description of an item that lacks that key, then clear it again: no pending edit remains. Clear an existing display name or description: saving writes `""`.
- Open items with a mixed-case (`rare`) or custom (`Essential`) rarity: the value stays as stored until a different rarity is selected.
- Export a patch and verify that it targets only edited fields. Cover an existing text value being replaced, a missing key being added and a lowercase rarity remaining untouched until explicitly changed.
