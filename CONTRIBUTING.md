# Contributing

Pull requests in English or Portuguese are welcome.

## Sending a song

1. Add `songs/your-song.rb`. Use lowercase letters, numbers and hyphens in the name.
2. Start it with the four header lines. All are required:

   ```ruby
   # title: My Song
   # artist: your-github-name
   # style: lofi
   # length: 90
   ```

   `length` is in seconds, up to 600. The song fades out over its last 4 seconds, so a `live_loop` does not need an ending.
3. Render it and listen:

   ```sh
   studio/render.sh songs/your-song.rb
   loop-fm --station dist
   ```

   No Docker? Open the pull request anyway: CI renders it, and the audio is in the `station` artifact of the run.

### Rules

- **It has to be yours.** No covers and no melodies from other people's songs, even rearranged: the composition is still protected.
- Use the synths and samples that come with Sonic Pi 3.2.2, the version the studio runs. External samples are not supported.
- By sending a song you agree to publish it under the [MIT license](LICENSE).

### If the render fails

- An error in the song shows the message and the line.
- `audio glitches` means the machine was busy while recording. Close what is heavy and run it again.

## Changing the player

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
```

`cargo run -- --station dist --mute` runs the radio without making a sound.

Commits follow [Conventional Commits](https://www.conventionalcommits.org/), such as `feat(songs): add my song`.
