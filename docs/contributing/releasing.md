# Release a new version

Publish the packages `porpoise`, `porpoise-build` and `porpoise-macros` on crates.io. You need the right to publish them, and to push to this repository. A published version cannot be changed.

1. Set the new version in the main `Cargo.toml`: once under `[workspace.package]`, and in the three lines under `[workspace.dependencies]`.
2. If a public name changed, add the old and the new name to [Upgrade a game](../upgrading.md).
3. Get [porpoise-samples](https://github.com/PorpoiseGC/porpoise-samples) in a folder beside your copy of Porpoise, and run the checks for a release. They need Docker and [gcdev](../glossary.md#gcdev), and take an hour or more:

   ```bash
   python3 tool/check_release.py
   ```

   They run [all other checks](checks.md), and play each sample with its scripts and with random buttons. They also load the saves of earlier versions, and measure size, memory and the cost of a [frame](../glossary.md#frame).

4. Open `target/release-check/report.html`. Look at each screenshot that changed, and at each number in red: it is more than 10% above the last release. Then play some games by hand with `porpoise samples`, because no script knows how a game feels.
5. When everything is right, keep the numbers for the next release. This command runs the checks again:

   ```bash
   python3 tool/check_release.py --keep --save-numbers
   ```

6. Keep a save of this version for each sample that saves. In the folder of the samples, [with your copy of Porpoise](checks.md#try-the-samples-with-your-change), run this command. The example is for version 0.2.0:

   ```bash
   python3 ../framework/tool/old_saves.py star-catcher --write 0.2.0
   ```

   The next release fails its checks if this version has no saves in `tool/old-saves`.

7. Commit the version, the numbers and the saves, and push them.
8. Try the upload, and then publish:

   ```bash
   cargo publish --workspace --dry-run
   ```

   ```bash
   cargo publish --workspace
   ```

9. Tag the same commit, and push the tag:

   ```bash
   git tag v0.2.0 && git push origin v0.2.0
   ```

10. Make a game with `porpoise new trial`. Its `Cargo.toml` must name the new version. If it names a commit, the tag is missing, or something in `crates` changed after it.
11. Add a card file from the published version to `checks/card-check/saves`. The [README of Card Check](../../checks/card-check/README.md) says what it must contain.
12. In porpoise-samples, set the new version in `Cargo.toml`, and run `porpoise test`.
13. In [gamecube.guide](https://github.com/PorpoiseGC/gamecube.guide), set the new commit in `data/projects.json`. The website shows the docs of that commit.

`porpoise new` compares the folder `crates` with the tag. After any change there, new games name a commit until the next release.
