# The steps of stratum's in-game run, for amml's runner (docs/ingame.md in amml). The mod is the gate build: it logs
# the proof lines of the ghost mesh, the block entities, the features and the build rows. The logs are `loader`,
# `modmanager` and `stratum`. Posted mouse messages never reach the game in the background, so no row needs the mouse.

ingame_play() {
  wait_line modmanager "manager enabled" 180 || true
  wait_line stratum "stratum linked" 120 || true
  wait_line loader 'top screen name .*hud_screen' 120 || return 0
  sleep 5
  alive || return 0
  wait_line stratum "world joined epoch=" 30 || true
  wait_line stratum "world key kind=local" 30 || true
  wait_line stratum "gate mesh built quads=[1-9][0-9]*" 30 || echo "FAIL wait: no 'gate mesh built' line with quads > 0"
  wait_line stratum "gate block from_state ok name=minecraft:stone" 30 || echo "FAIL wait: no 'gate block from_state ok' line"
  wait_line stratum "gate rotated ok" 30 || echo "FAIL wait: no 'gate rotated ok' line"
  wait_line stratum "gate drawn frames=(6[0-9]|[7-9][0-9]|[1-9][0-9]{2,})" 60 || echo "FAIL wait: no 'gate drawn' line with frames >= 60"
  wait_line stratum "gate block entity drawn kind=chest" 30 || echo "FAIL wait: no 'gate block entity drawn kind=chest' line"
  wait_line stratum "gate skull drawn shape=" 30 || echo "FAIL wait: no 'gate skull drawn' line"
  wait_line stratum "feature on name=easy_place" 30 || true
  wait_line stratum "feature on name=picker" 30 || true
  wait_line stratum "build conditions local=" 30 || true
  if [ "$(count_lines stratum 'build conditions .*operator=true')" -gt 0 ]; then
    wait_line stratum "gate build kinds count=[1-9][0-9]*" 60 || echo "FAIL wait: no 'gate build kinds' line with count > 0"
    wait_line stratum "gate build command sent" 30 || echo "FAIL wait: no 'gate build command sent' line"
    wait_line stratum "gate block changed pos=" 30 || echo "FAIL wait: no 'gate block changed' line"
    wait_line stratum "gate build block placed" 60 || echo "FAIL wait: no 'gate build block placed' line"
  fi
  shot ghost
  # one focus gain then one loss: a loss raises client.app_focus_lost only when the focus changes
  post_focus gain
  sleep 1
  post_focus loss
  sleep 2
}

ingame_check() {
  local event area game_version turn_all turn_ok turn_bad label first
  for event in render.world_rendered render.block_entity_pass world.block_changed player.use_pressed player.build_block client.app_focus_lost; do
    check loader "event offered .*\"${event//./\.}\"" "event offered $event"
  done
  for area in client.read client.world_info actor.read options.view_distance \
    render.world_canvas render.block_mesher world.block_states render.water_tint \
    render.block_entities render.chest_pair render.skull_pose \
    world.blocks player.build player.pick_range hud.select_hotbar inventory.read inventory.request \
    client.send_command actor.game_type actor.permission world.kinds_in_box input.lease player.hit_result; do
    check loader "area adapter .*\"${area//./\.}\"" "area adapter $area"
  done
  check stratum "stratum linked" "link"
  check stratum "world joined epoch=" "world joined epoch"
  check stratum "world key kind=local" "world key kind=local"
  check stratum "gate mesh built quads=[1-9][0-9]*" "gate mesh built (quads > 0)"
  check stratum "gate drawn frames=(6[0-9]|[7-9][0-9]|[1-9][0-9]{2,})" "gate drawn (frames 60 or more)"
  check stratum "gate block from_state ok name=minecraft:stone" "gate block from_state ok"
  check stratum "gate rotated ok" "gate rotated ok"
  check stratum "gate block entity drawn kind=chest" "gate block entity drawn chest"
  # the mod names the skull shape from the version in AppxManifest.xml; `unknown` means it could not read the version
  game_version=$(grep -o -m 1 'Version="[0-9.]*"' "$instance/AppxManifest.xml" 2> /dev/null | head -n 1 | cut -d '"' -f 2 || true)
  check stratum "gate skull drawn shape=[0-9]+\.([0-9]+|x)" "gate skull drawn (a known shape, game ${game_version:-version not read})"
  check stratum "feature on name=easy_place" "feature on easy_place"
  check stratum "feature on name=picker" "feature on picker"
  check stratum "build conditions local=true cheats=true operator=(true|false) creative=true" "build conditions (local, cheats, creative)"
  if [ "$(count_lines stratum 'build conditions .*operator=true')" -gt 0 ]; then
    check stratum "gate build probe exact=[1-9][0-9]*" "gate build probe (exact > 0)"
    turn_all=$(count_lines stratum "gate build probe .*turn_mismatches=")
    turn_ok=$(count_lines stratum "gate build probe .*turn_mismatches=(0|\[\])([^0-9]|$)")
    turn_bad=$(( turn_all - turn_ok ))
    if [ "$turn_bad" -eq 0 ]; then ok "gate build probe: no turn_mismatches"; else fail "gate build probe has turn_mismatches"; fi
    check stratum "gate build kinds count=[1-9][0-9]*" "gate build kinds (count > 0)"
    check stratum "gate build command sent" "gate build command sent"
    check stratum "gate block changed pos=" "gate block changed"
    check stratum "gate build block placed" "gate build block placed"
  else
    info "build rows" "attended (operator=false)"
  fi
  check stratum "gate freed meshes=[0-9]+ reason=world_left" "close: gate freed (world_left)"
  # the first value of each lead-check line, loader log first then stratum log
  for label in "app focus thread" "actor permission read" "build delay read" "build block thread" "kinds scan time" "mesher build time" "option key"; do
    first=$( { run_lines loader; run_lines stratum; } | grep -F -m 1 "$label" || true)
    if [ -n "$first" ]; then info "$label" "$first"; else info "$label" "no line in this run"; fi
  done
  [ -f "$out_dir/ghost.png" ] && info "screenshot" "$out_dir/ghost.png"
  return 0
}
