# Choose a disc ID

Every GameCube disc has an ID of six characters. [Swiss](glossary.md#swiss) names the settings and cheats of a game after it, and some memory card adapters use it to choose a card. Two games with the same ID get mixed up. Choose an ID before you publish a game for the first time.

Put it into the `Cargo.toml` of your game:

```toml
[package.metadata]
id = "ZMLEXY"
```

If you do not use Porpoise, you can still follow this page. The ID is in the first six bytes of a disc image.

## What the characters mean

Use capital letters and digits:

| Characters | In `ZMLEXY` | What to choose |
|---|---|---|
| 1 | `Z` | Always `Z`, for a game that is not sold in shops. No published GameCube disc in the lists of [Dolphin](glossary.md#dolphin) and GameTDB starts with it. Most start with `G` |
| 2 and 3 | `ML` | Two characters for the game, such as letters from its title |
| 4 | `E` | The region. Porpoise makes every image for North America, which is `E`. `P` is Europe, and `J` is Japan |
| 5 and 6 | `XY` | Two characters for you, the same in all your games |

Without an `id`, Porpoise makes the two characters from the name of the game and ends the ID with `00`. Another game can get the same ID, and a new name changes it.

## Choose one that is free

1. Look for two free characters for yourself in the [list of authors](#authors).
2. Look for two free characters for your game in the [list of games](#games). Swiss names the settings after the first four characters only, so they must be free even if the other game is by another author.
3. Add both to the lists in a pull request.

## Keep it

- **Never change the ID of a published game.** Players would lose their settings, and with some memory card adapters also their saves.
- **Use the same ID for a new version.** Only another game needs another ID.

## Authors

| Characters | Author |
|---|---|
| `00` | No author. Porpoise made the ID from the name |
| `PP` | [PorpoiseGC](https://github.com/PorpoiseGC) |

## Games

| ID | Game |
|---|---|
| `Z00EPP` to `Z14EPP` | [The samples of Porpoise](https://github.com/PorpoiseGC/porpoise-samples) |
| `ZCAEPP` | [Cubeaway](https://github.com/PorpoiseGC/cubeaway) |
| `ZKGEPP` | [The Keeper's Glass](https://github.com/PorpoiseGC/demo-keepers-glass) |
| `ZSFEPP` | [Sunfold](https://github.com/PorpoiseGC/demo-sunfold) |
