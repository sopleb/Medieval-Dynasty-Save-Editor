# Medieval Dynasty save format

As verified against game version 2.7.0.5 saves (single player and multiplayer). Anything marked
*unverified* is a reading of the data, not something checked against the game's code.

## Files

`%LOCALAPPDATA%\Medieval_Dynasty\Saved\SaveGames\` on Windows. Under Proton the same path sits inside
`steamapps/compatdata/1129580/pfx/drive_c/users/steamuser/AppData/Local/`.

| File | What |
| --- | --- |
| `<name>.sav` | The whole world: players, village, NPCs, buildings, quests (≈4 MB) |
| `<name>_Label.sav` | The load menu's summary: `Time`, `SaveTime`, `Version`, `UserSaveName`, `SaveGameName`, `IsMultiSave` |
| `Autosave_<world>.sav`, `Autosave1_…`, `Autosave2_…` | Rotating autosaves, same format |
| `Settings/`, `MutedPlayers/` | Game settings; not world saves |

Reeve edits only `<name>.sav`. The label file isn't touched, so the load menu can show the old
in-game time until the game saves again.

## Container

Plain, uncompressed Unreal Engine 4.27 `SaveGame` (GVAS), no checksum. Save game version 2, class
`/Game/Blueprints/Saves/SAVE_Game.SAVE_Game_C`, then a `None`-terminated property list and 4 zero bytes.

Property tag: `FString name, FString type, i32 size, i32 arrayIndex`, type-specific tag data, `u8`
has-guid (+16 bytes), then `size` bytes of value. Blueprint struct members carry a GUID tail, for example
`Health_5_87035C8C4554FD207A64F392A82F8C80`. Reeve matches on the part before `_<n>_<32 hex>`.

The parser (`src-tauri/src/gvas/`) rebuilds every tested save byte for byte. Values it can't decode with
certainty stay raw: map/set elements of struct type are decoded heuristically and kept only if they
re-encode to the same bytes. Only one field in the tested saves stays raw, a quest description `FText`
with a history type other than None/Base.

## World (top level)

| Property | Type | Meaning |
| --- | --- | --- |
| `Time` | `ST_Time` | `Hour`, `Minute`, `Second`, `Day`, `Year` |
| `DynastyReputation` | Int | Dynasty reputation |
| `Technology.Points` | Str | Four space-separated totals. Labelled Building, Production, Farming, Survival (the four `TechnologyType_*` names in the pak); the order is *unverified* |
| `Technology.SchemesData` | Str[] | Unlocked recipes, `"<id> 1"` |
| `TaxData` | Str | `"3735 0 0"`, *unverified* (tax owed?) |
| `ResourceStorage_Data`, `FoodStorage_Data` | Str[] | Village storage item lines (8 fields, below) |
| `Multi_PlayersData` | `ST_SAVE_Player[]` | Every player, also in single player |
| `IsMultiSave` | Bool | Multiplayer world |
| `NPCs`, `Buildings`, `Animals`, `Fields`, … | struct arrays | Villagers, buildings, husbandry animals, fields |
| `XPGainMultiplier`, `DaysPerSeason`, `UnlimitedWeight`, … | Float/Int/Bool | Custom difficulty. Each has an `_OnSeasonChange` twin with the same value; Reeve writes both |

## Player (`ST_SAVE_Player`)

| Member | Type | Meaning |
| --- | --- | --- |
| `Name` | Text (history None, culture-invariant string) | Character name |
| `Sex` | `E_Sex` | `NewEnumerator0` male, `NewEnumerator1` female |
| `Age` | Float | |
| `PlayerID` | Guid | Matches a multiplayer client |
| `Stats` | `ST_SAVE_LifeStats` | `Health`, `Stamina`, `Food`, `Water` as 0..1; `Temp` (Kelvin), `Dirtness`, `Poison`, `Poisoned`, `Alcohol` |
| `Skills` | `ST_SAVE_Skills` | For each of `E` Extraction, `H` Hunting, `F` Farming, `D` Diplomacy, `S` Survival, `C` Crafting: `<c>_L` level (Int), `<c>_P` XP (Float), `<c>_Pt` unspent points (Int) |
| `Talents` | `ST_SAVE_Talents` | `ExtractionTalents` … `CraftingTalents`, Int[10] each: rank bought per talent |
| `EQ_Data` | Str[] | Inventory item lines (11 fields, below) |
| `Pos`, `Rot` | Vector, Rotator | Where the player stands |

## Item lines

Player inventory (`EQ_Data`), 11 space-separated fields:

```
Bow 1 0 1 0 4 1000 1000 0 809 0
id  count ? inUse ? quickSlot ? ? ? condition owner
```

Storage lines have 8: the player line without fields 3–5 (`inUse`, the unknown after it, `quickSlot`).

**owner** (last field, `E_Ownership`): `0` is yours, meaning the player, village storage and your buildings.
Other villages' and NPCs' stock uses `3` to `7`, which looks like one value per village. An item in your
inventory with a non-zero owner shows as stolen (red) in game. Confirmed in game.

**condition** is not a percentage. For tools and clothes it is durability, and a new item's value varies by
type (Pickaxe 8000, BronzeAxe 5000, CopperHoe 1280, Pants 500, SimpleShoes 200). For food and arrows it is a
fixed per-type value (Meat 100, DriedMeat 600, StoneArrow 30, CopperArrow 50), not wear. A new item's
value is the item table's `Stats.HP` x 10 (`DT_ListOfItems`; verified for every item checked against a
save). `Settings.UseCondition` marks items whose condition is durability. For ids the bundled table lacks,
Reeve falls back to the highest condition on that id in other villages' stock, which is unworn. Food lines also vary field 7 as they spoil (*unverified*).

Coins are an ordinary `Coin` stack, but the count is in **tenths**: `Coin 6890` is 689.0 coins in game
(confirmed in game). Other items count whole units.

## NPCs (`NPCs`, `ST_SAVE_NPC[]`)

| Member | Type | Meaning |
| --- | --- | --- |
| `NPC_ID` | Str | `NPC_G_…` / `NPC_M_…`; family fields refer to these |
| `Name` | Text | |
| `Sex` | Byte | 0 male, 1 female |
| `Age` | Float | |
| `Ownership` | Byte | 0 your village, 1 no village, 3–7 other villages (same numbers as item ownership) |
| `Mood` | Float | 0 to about 13 in the saves seen; scale *unverified* |
| `Affection` | Int | Single-player affection |
| `CoopAffections` | Int[] | Multiplayer affection, parallel to `Dialogue.InteractedNetIDs` |
| `Dialogue.InteractedNetIDs` | Str[] | Player net IDs, `<steamid>_+_|<eos id>`; also in top-level `PlayerUniqueNetIDs` |
| `Dialogue.CoopTalkChAffection`, `Dialogue.CoopSmallTalks` | Float[], Int[] | Also parallel to the net IDs (always the same length in the saves seen) |
| `PartnerID`, `MomID`, `DadID`, `SiblingsID`, `ChildrenID` | Str / Str[] | Family, by `NPC_ID`; partners point at each other |
| `PossHusband` | `ST_MatchingNPC[]` | Marriage candidates: `NPC_ID` and a 0..1 match score |
| `IsPregnant`, `TimeBirth`, `BabyChance`, `HasInfant` | | Pregnancy |
| `IsStoryNPC`, `Vendor` | Bool | |

Reeve edits affection (adding a player's entry to all four parallel lists when they have none) and mood.
Marriages and children are read-only.
