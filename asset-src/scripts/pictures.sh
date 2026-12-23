#!/bin/sh
# Save pictures of models from Bevy without opening a window: pictures.sh <kind> <folder> <id>…
# Kinds: teams, clips, zoom, family, board, land. {id} in the folder stands for the id of the model.
set -eu
folder=$(dirname "$0")/../viewer
nice -n 15 cargo build -q -j 8 --locked --manifest-path "$folder/Cargo.toml"
exec nice -n 15 timeout 300 gamescope --backend headless -r 30 -W 320 -H 200 -- "$folder/target/debug/viewer" --save "$@"
