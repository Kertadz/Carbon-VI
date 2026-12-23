use mlua::Lua;
#[test]
fn renders_only_on_the_phone_texture() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        local focused=42
        local opened=true
        local held=false
        vise.gameui.phone.is_open=function()return opened end
        vise.gameui.phone.selected_app=function()return {id=focused} end
        vise.gameui.phone.overlay_set=function(id,on)
            assert(id==5)
            held=on
        end
        tick(.1)
        reply({services={"spotify"},selected="spotify",listening=true})
        tick(1.6)
        press(16)
        assert(not glass_frames and not held)
        focused=5
        press(16)
        assert(held and glass_frames==glass_closed and glass_frames>0)
        opened=false
        tick(.1)
        assert(not held)
        local before=glass_frames
        press("F3")
        assert(glass_frames==before)
        opened=true
        no_texture=true
        press(16)
        assert(held)
        tick(2)
        assert(not held and glass_frames==before)
        unload()
    "#,
    )
    .exec()
    .unwrap();
}

#[test]
fn keeps_the_active_phone_surface_until_its_views_go_stale() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        local selected=-1
        local switches=0
        local last={[0]=.02,[1]=.3}
        vise.ui.glass_debug=function(op,slot)
            if op==0 then return 2 end
            if op==1 then selected=slot switches+=1 return slot end
            if op==2 then
                return 0,"[0] 512x1024 fmt=29 flags=0x1 slots=1 last="..last[slot].."s"
            end
            if op==3 then return selected end
            return 0
        end
        tick(.1)
        reply({services={"spotify"},selected="spotify"})
        tick(1.6)
        tile.on_open()
        tick(.3)
        assert(selected==0 and switches==1)
        last[0],last[1]=.4,.01
        tick(1.2)
        assert(selected==0 and switches==1)
        last[0]=1.7
        tick(.8)
        assert(selected==1 and switches==2)
        shot("linear_palette")
        local red,green,blue=shots.linear_palette:match("^r\t0\t0\t512\t1024\t([^\t]+)\t([^\t]+)\t([^\t]+)")
        assert(math.floor(tonumber(red)*255+.5)==2)
        assert(math.floor(tonumber(green)*255+.5)==4)
        assert(math.floor(tonumber(blue)*255+.5)==8)
        unload()
        "#,
    )
    .set_name("stable_phone_surface.luau")
    .exec()
    .unwrap();
}

#[test]
fn stock_vise_does_not_show_a_tile_or_overlay() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load("vise.ui.glass_begin=nil").exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        reply({services={"spotify"},selected="spotify",listening=true})
        tick(.2)
        press("F3")
        assert(not tile and not glass_frames)
    "#,
    )
    .exec()
    .unwrap();
}
#[test]
fn player_status_and_language_follow_windows_with_manual_override() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        tick(.1)
        reply({services={"spotify"},selected="spotify",language="ru"})
        tick(1.6)
        tile.on_open()
        tick(.3)
        reply({service="spotify",state=true,desktop=false})
        shot("auto_russian")
        assert(not shots.auto_russian:find("Open Spotify",1,true))
        press("UP") press("UP") press("ENTER")
        press("DOWN") press("ENTER")
        assert(vise.storage.get("language")=="en")
        reply({services={"spotify"},selected="spotify",language="ru"})
        press("BACKSPACE")
        shot("manual_english")
        assert(shots.manual_english:find("Open Spotify",1,true))
        reply({service="spotify",state=true,desktop=true,can_play=true})
        shot("ready")
        assert(not shots.ready:find("Carbon VI radio",1,true))
        unload()
    "#,
    )
    .exec()
    .unwrap();
}
#[test]
fn retry_registration_when_the_phone_opens() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(
        r#"
        local api = require("game_ui")
        local add = api.phone.app
        opened=false
        attempts=0
        vise.gameui.phone.is_open=function()return opened end
        api.phone.app=function(o)
            attempts+=1
            if not opened then return nil,"unavailable" end
            return add(o)
        end
    "#,
    )
    .exec()
    .unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        tick(.1)
        reply({services={"spotify"},selected="spotify"})
        tick(1.6)
        assert(attempts==1 and not tile)
        opened=true
        tick(.016)
        assert(attempts==2 and tile.label=="Carbon VI")
        tile.on_open()
        tick(.3)
        local n=#history
        press("F4")
        assert(#history==n)
        press("L")
        assert(#history==n)
        press("RIGHT") press("ENTER")
        assert(last.cmd=="next" and last.service=="spotify")
        tick(6)
        assert(attempts==2)
    "#,
    )
    .exec()
    .unwrap();
}
#[test]
fn phone_navigation_and_rendering_without_optional_libraries() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load("utf8=nil; bit32=nil; vise.storage.set('volume','68')")
        .exec()
        .unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .set_name("carbon_vi.luau")
        .exec()
        .unwrap();
    lua.load(include_str!("scenario.luau"))
        .set_name("carbon_scenario.luau")
        .exec()
        .unwrap();
    if let Ok(dir) = std::env::var("CARBON_SHOTS") {
        let shots = lua.globals().get::<mlua::Table>("shots").unwrap();
        for p in shots.pairs::<String, String>() {
            let (k, v) = p.unwrap();
            std::fs::write(std::path::Path::new(&dir).join(format!("{k}.tsv")), v).unwrap();
        }
    }
}

#[test]
fn track_metadata_stays_consistent_while_skipping() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        local title="A recording whose full title cannot fit in one line of the tiny display"
        tick(.1)
        reply({services={"spotify"},selected="spotify"})
        tick(1.6)
        tile.on_open()
        tick(.3)
        reply({state=true,service="spotify",title=title,artist="Test band",
           cover="carbon_vi/covers/old.jpg",can_play=true,routed=true,
           playing=true,duration=243000,progress=81000})
        raw_keys(2^2,2^2) tick(.016)
        raw_keys(0,0) tick(.016)
        raw_keys(2^4,2^4) tick(.016)
        assert(last.cmd=="next")
        local skipped=last.seq
        raw_keys(nil,nil)
        shot("switching")
        assert(not shots.switching:find("old.jpg",1,true))
        assert(not shots.switching:find("4:03",1,true))
        reply({service="spotify",seq=skipped,ok=false})
        reply({state=true,service="spotify",title="",routed=true})
        shot("metadata_gap")
        assert(shots.metadata_gap:find("A recording",1,true))
        assert(not shots.metadata_gap:find(title,1,true))
        assert(shots.metadata_gap:find("old.jpg",1,true))
        press("ENTER")
        reply({state=true,service="spotify",title="New track",artist="New artist",
            cover="carbon_vi/covers/new.jpg",timing=false})
        shot("new_track")
        assert(shots.new_track:find("New track",1,true))
        assert(shots.new_track:find("new.jpg",1,true))
        assert(not shots.new_track:find("old.jpg",1,true))
        assert(not shots.new_track:find("4:03",1,true))
        local count=#history
        press(1) press("L") press(nil,"RB") press(nil,"RT")
        assert(#history==count)
        unload()
    "#,
    )
    .set_name("track_metadata_stays_consistent_while_skipping.luau")
    .exec()
    .unwrap();
}

#[test]
fn keyboard_and_pad_reach_player_controls() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        local key_block=0
        local function volume_command(cmd)
            for i=#history,1,-1 do
                if history[i].cmd==(cmd or "volume") then return history[i] end
            end
        end
        vise.input.block_game_keys=function(n) key_block=n return true end
        tick(.1)
        reply({services={"spotify"},selected="spotify"})
        tick(1.6)
        tile.on_open()
        tick(.3)
        reply({state=true,service="spotify",title="Playing",playing=true,desktop=true,
               can_play=true,progress=30000,duration=190000})
        raw_keys(0,0)
        press("SPACE") assert(last.cmd=="toggle", "stock keyboard works with native input active")
        raw_keys(nil,nil)
        press("RIGHT") press("RIGHT") press("SHIFT") assert(last.cmd=="repeat")
        press("LEFT") press("LEFT") press("LEFT") press("LEFT") press(nil,"A") assert(last.cmd=="shuffle")
        press(nil,"DPAD_RIGHT") press(nil,"DPAD_RIGHT")
        press("LEFT") press("ENTER") assert(last.cmd=="prev")
        reply({service="spotify",seq=last.seq,ok=false})
        press("RIGHT") press("RIGHT") press("ENTER") assert(last.cmd=="next")
        reply({service="spotify",seq=last.seq,ok=false})
        press(nil,"DPAD_UP")
        press(nil,"DPAD_LEFT")
        assert(last.cmd=="seek" and last.value>0)
        press(nil,"DPAD_DOWN") press(nil,"DPAD_DOWN")
        press(nil,"DPAD_LEFT")
        assert(volume_command().value==95)
        assert(vise.storage.get("volume")=="95")
        press(nil,"A")
        assert(volume_command().value==0)
        assert(vise.storage.get("volume")=="95" and vise.storage.get("radioMuted")=="on")
        shot("muted")
        assert(shots.muted:find("0%",1,true))
        press(nil,"A")
        assert(volume_command().value==95 and vise.storage.get("radioMuted")=="off")
        reply({volumeSample=true,service="spotify",clientVolume=20,clientVolumeStep=10})
        press(nil,"DPAD_LEFT")
        assert(volume_command().value==90 and vise.storage.get("volume")=="90")
        assert(volume_command("spotify_volume")==nil)
        shot("game_volume")
        assert(shots.game_volume:find("Game volume",1,true))
        assert(input_lease and key_block==1)
        press("R")
        assert(not input_lease and key_block==0)
        assert(last.cmd~="open_radio")
        vise.gameui.phone.is_open=function() return false end
        tick(.016)
        assert(last.cmd~="open_radio")
        local frames=glass_frames
        tick(.8)
        assert(glass_frames==frames)
        unload()
    "#,
    )
    .set_name("keyboard_and_pad_reach_player_controls.luau")
    .exec()
    .unwrap();
}

#[test]
fn gameplay_shortcuts_preserve_phone_and_radio_bindings() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load("vise.storage.set('shortcutKey2','80'); vise.storage.set('shortcutKey3','84'); vise.storage.set('shortcutKey4','71'); vise.storage.set('shortcutKey5','73'); vise.storage.set('shortcutKey6','75'); vise.storage.set('shortcutKey7','77'); vise.storage.set('shortcutKey8','74'); vise.storage.set('shortcutPad6','8')")
        .exec()
        .unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        local raised=false
        vise.gameui.phone.is_open=function() return raised end
        tick(.1)
        reply({services={"spotify"},selected="spotify",listening=true})
        local mapping=history[#history-1]
        assert(mapping.cmd=="bindings" and mapping.keys[1]==0 and mapping.pads==nil)
        assert(mapping.keys[4]==71 and mapping.keys[5]==73 and mapping.keys[6]==75)
        shortcut(4) assert(last.cmd=="toggle")
        shortcut(5) assert(last.cmd=="prev")
        shortcut(6) assert(last.cmd=="next")
        shortcut(7) assert(last.cmd=="volume" and last.value==0)
        shortcut(7) assert(last.cmd=="volume" and last.value==100)
        tick(1.6)
        assert(tile.icon_path=="carbon_vi/icon.png")
        local before=#history
        shortcut(1)
        assert(#history==before)
        shortcut(3)
        assert(last.cmd=="tune_radio")
        local tune_seq=last.seq
        reply({service="spotify",seq=tune_seq,tuneRadio=true})
        tick(.016)
        assert(last.cmd=="station_step" and last.phase==1)
        tick(.12)
        assert(last.cmd=="station_step" and last.phase==0)
        reply({service="spotify",seq=last.seq,stationStep=2})
        reply({service="spotify",seq=tune_seq,tuneFinished=true,outputDirect=false})
        shortcut(8)
        assert(last.cmd=="direct_output" and last.value==true)
        reply({service="spotify",seq=last.seq,outputDirect=true})
        shortcut(3)
        assert(last.cmd=="tune_radio")
        reply({service="spotify",seq=last.seq,tuneFinished=true,ok=false})
        shortcut(8)
        assert(last.cmd=="direct_output" and last.value==false, "failed tune keeps the current output")
        shortcut(2)
        assert(last.cmd=="open_phone" and not glass_frames)
        raised=true
        tick(.25)
        tick(.016)
        assert(glass_frames and glass_frames==glass_closed and input_lease)
        tick(.25)
        shot("audio_outputs")
        assert(shots.audio_outputs:find("\tRadio\t",1,true))
        assert(shots.audio_outputs:find("\tDirect\t",1,true))
        local function last_output()
            for i=#history,1,-1 do
                if history[i].cmd=="direct_output" then return history[i].value end
            end
        end
        press("LEFT") press("DOWN") press("DOWN")
        press(nil,"DPAD_RIGHT") press(nil,"A")
        assert(last_output()==true)
        press("LEFT") press("ENTER")
        assert(last_output()==false)
        unload()
        "#,
    )
    .exec()
    .unwrap();
}

#[test]
fn keyboard_shortcuts_remain_opt_in_and_replace_duplicate_bindings() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        local function last_binding()
            for i=#history,1,-1 do
                if history[i].cmd=="bindings" then return history[i] end
            end
        end
        tick(.1)
        reply({services={"spotify"},selected="spotify"})
        local mapping=last_binding()
        assert(mapping.cmd=="bindings" and mapping.pads==nil)
        for i=1,8 do assert(mapping.keys[i]==0) end
        local before=#history
        for i=1,8 do shortcut(i) end
        assert(#history==before)
        tick(1.6)
        tile.on_open()
        tick(.3)
        press("UP") press("UP") press("ENTER")
        for i=1,3 do press("DOWN") end
        press("ENTER") press("ENTER") press("ENTER")
        assert(last.cmd=="capture_binding" and last.device==1)
        press("R")
        assert(last.cmd=="capture_binding" and last.device==1, "R is assignable while recording a key")
        binding(last.id+1, 71)
        assert(last.cmd=="capture_binding")
        binding(last.id,71)
        tick(.20)
        assert(last_binding().keys[2]==71)
        assert(vise.storage.get("shortcutKey2")=="71")
        press("DOWN") press("ENTER") press("ENTER")
        assert(last.cmd=="capture_binding" and last.device==1)
        binding(last.id,71)
        tick(.20)
        assert(last_binding().keys[2]==0 and last_binding().keys[3]==71)
        assert(vise.storage.get("shortcutKey2")=="0")
        press("DOWN") press("ENTER") press("ENTER")
        assert(last.cmd=="capture_binding" and last.device==1)
        binding(last.id,71)
        tick(.20)
        assert(last_binding().keys[4]==71 and last_binding().keys[3]==0)
        press("R")
        assert(input_lease)
        for i=1,5 do
            if not input_lease then break end
            press(nil,"B")
        end
        assert(input_lease==false)
        vise.gameui.phone.is_open=function() return false end
        shortcut(4)
        assert(last.cmd=="toggle")
        unload()
        "#,
    )
    .set_name("configure_shortcuts.luau")
    .exec()
    .unwrap();
}

#[test]
fn controller_back_keeps_phone_open_and_animations_can_be_disabled() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        local inputs=true
        vise.gameui.phone.set_inputs=function(on) inputs=on return true end
        vise.gameui.phone.focus_seq=function() return 7 end
        vise.input.block_game_keys=function() return true end
        tick(.1)
        reply({services={"spotify"},selected="spotify",listening=true})
        tick(1.6)
        assert(tile.stock_id==nil)
        tile.on_open()
        tick(.3)
        assert(not inputs)
        press(nil,"DPAD_UP") press(nil,"DPAD_UP")
        press(nil,"A")
        for i=1,4 do press(nil,"DPAD_DOWN") end
        press(nil,"A")
        assert(vise.storage.get("animations")=="off")
        local before=glass_frames
        press(nil,"B")
        tick(.016)
        assert(not inputs and glass_frames>before and input_lease)
        shot("back_from_settings")
        assert(shots.back_from_settings:find("Game volume",1,true))
        press(nil,"B")
        assert(inputs and input_lease==false)
        unload()
        "#,
    )
    .set_name("controller_back_and_animations.luau")
    .exec()
    .unwrap();
}
