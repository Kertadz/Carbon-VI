use mlua::Lua;

#[test]
fn duo_switches_player_and_ignores_old_windows_snapshots() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau")).exec().unwrap();
    lua.load(r#"
        tick(.1)
        local both={"spotify","yandex"}
        reply({services=both,selected="spotify"})
        tick(1.6)
        tile.on_open()
        tick(.3)
        reply({service="spotify",state=true,desktop=true,title="Before",cover="before.jpg"})
        press("UP") press("UP") press("RIGHT") press("ENTER")
        tick(.3)
        shot("settings")
        assert(shots.settings:find("Music service",1,true))
        press("ENTER") press("DOWN") press("ENTER")
        assert(last.cmd=="select_player" and last.value=="yandex")
        reply({services=both,selected="yandex",direct=false})
        reply({service="spotify",state=true,title="Late",cover="before.jpg"})
        tick(.3)
        assert(last.service=="yandex" and last.cmd=="state")
        shot("clean")
        assert(not shots.clean:find("before.jpg",1,true))
        assert(not shots.clean:find("Late",1,true))
        reply({service="yandex",state=true,desktop=true,title="After",cover="after.jpg"})
        shot("active")
        assert(shots.active:find("after.jpg",1,true))
        assert(shots.active:find("Yandex Music",1,true))
        press("ENTER")
        assert(last.cmd=="toggle" and last.service=="yandex")
        press("UP") press("UP") press("ENTER")
        assert(last.cmd=="select_player" and last.value=="spotify")
        reply({services=both,selected="yandex",selectionFailed=true})
        tick(.3)
        shot("failed")
        assert(shots.failed:find("Could not switch",1,true))
        assert(last.service=="yandex")
        unload()
    "#).exec().unwrap();
}

#[test]
fn classic_without_native_phone_stays_hidden_until_f8_and_recovers() {
    let lua=Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(r#"
        vise.ui.glass_begin=nil
        vise.gameui.phone.is_open=function()return false end
        vise.gameui.phone.screen_rect=function()return nil end
        vise.gameui.status=function()
            return "pictures=ready; phone=unavailable (verified 13 of 14); phone_app_events=not_supported; phone_grid_v1=not_supported"
        end
        local p=require("game_ui").phone
        local add=p.app
        attempts=0
        p.app=function(o) attempts+=1 return add(o) end
        labels={}
        vise.ui.draw_text_px=function(x,y,t,size,r,g,b,a,weight,align)
            assert(size>=6 and size<=128)
            labels[t]=true
            return true
        end
        vise.ui.measure_text_px=function(t,size) return #t*size*.35,size end
        vise.storage.set("shortcutKey2","75")
    "#).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau")).exec().unwrap();
    lua.load(r#"
        tick(.1)
        reply({services={"spotify","yandex"},selected="spotify",language="ru"})
        tick(12)
        assert(attempts==0 and not tile and not labels["Carbon VI"] and not labels.F8 and not input_lease)
        assert(next(labels)==nil)
        press("F8")
        tick(.25)
        assert(input_lease and labels["Радио"] and not labels.F8)
        press("F8")
        tick(.2)
        assert(not input_lease and not labels.F8)
        shortcut(2,75)
        tick(.4)
        assert(input_lease)
        press("BACKSPACE")
        vise.gameui.status=function()return "phone=ready; phone_app_events=ready" end
        tick(6)
        assert(tile and attempts==1)
        labels={}
        tick(.3)
        assert(not labels.F8)
        unload()
    "#).exec().unwrap();
}

#[test]
fn single_yandex_edition_uses_yandex_for_shortcuts_and_has_no_switcher() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load("vise.storage.set('shortcutKey6','75')").exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau")).exec().unwrap();
    lua.load(r#"
        tick(.1)
        reply({services={"yandex"},selected="yandex"})
        tick(1.6)
        shortcut(6)
        assert(last.cmd=="next" and last.service=="yandex")
        reply({service="yandex",seq=last.seq,ok=false})
        tile.on_open()
        tick(.3)
        reply({service="yandex",state=true,desktop=true,title="Лето"})
        shot("cyrillic")
        assert(shots.cyrillic:find(string.char(0xc3,0xa3),1,true))
        assert(not shots.cyrillic:find(string.char(0xc2,0xad),1,true))
        press("UP") press("UP") press("ENTER")
        tick(.3)
        shot("single")
        assert(not shots.single:find("Music service",1,true))
        assert(shots.single:find("System language",1,true))
        unload()
    "#).exec().unwrap();
}

fn run_player_test(scenario: &str) {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        tick(.1)
        reply({services={"spotify"},selected="spotify"})
        tick(1.6)
        tile.on_open()
        tick(.3)
        function track(progress, title)
            reply({state=true,service="spotify",desktop=true,can_play=true,routed=true,
                title=title or "Original",artist="Band",cover="old.jpg",playing=false,
                timing=progress~=nil,duration=if progress then 180000 else 0,progress=progress or 0})
        end
        track(60000)
        "#,
    )
    .exec()
    .unwrap();
    lua.load(scenario).exec().unwrap();
    lua.load("unload()").exec().unwrap();
}

#[test]
fn skip_waits_for_a_real_timeline_or_a_new_track() {
    run_player_test(
        r#"
        press("RIGHT") press("ENTER")
        track(nil)
        shot("missing")
        assert(shots.missing:find("Changing",1,true))
        assert(not shots.missing:find("old.jpg",1,true))
        track(0)
        shot("restarted")
        assert(shots.restarted:find("Original",1,true))
        press("ENTER")
        track(nil,"Second")
        shot("next")
        assert(shots.next:find("Second",1,true))
        "#,
    );
}

#[test]
fn missing_metadata_does_not_resume_paused_track() {
    run_player_test(
        r#"
        reply({state=true,service="spotify",title="",routed=true,playing=false})
        tick(1.1)
        shot("paused")
        assert(shots.paused:find("lucide-play.png",1,true))
        assert(shots.paused:find("1:00",1,true))
        tick(1)
        reply({state=true,service="spotify",title="",routed=false})
        shot("expired")
        assert(not shots.expired:find("Original",1,true))
        "#,
    );
}

#[test]
fn repeated_seeks_accumulate_until_spotify_catches_up() {
    run_player_test(
        r#"
        press("UP")
        press("RIGHT") assert(last.cmd=="seek" and last.value==70000)
        local first=last.seq
        press("RIGHT") assert(last.value==80000)
        reply({service="spotify",seq=first,ok=false})
        track(70000)
        press("RIGHT") assert(last.value==90000)
        reply({service="spotify",seq=last.seq,ok=false})
        press("LEFT") assert(last.value==60000)
        track(177000,"Another")
        press("RIGHT") assert(last.value==180000)
        tick(2)
        press("LEFT") assert(last.value==167000)
        "#,
    );
}

#[test]
fn capture_cancels_on_native_escape_and_controller_back() {
    run_player_test(
        r#"
        press("UP") press("UP") press("ENTER")
        for i=1,3 do press("DOWN") end
        press("ENTER") press("ENTER") press("ENTER")
        local id=last.id
        raw_keys(32,32) tick(.016)
        assert(last.cmd=="capture_binding" and last.device==0 and last.id==id)
        raw_keys(nil,nil)
        binding(id,71)
        assert(not vise.storage.get("shortcutKey2"))
        press("ENTER")
        assert(last.cmd=="capture_binding" and last.device==1)
        press(nil,"B")
        assert(last.cmd=="capture_binding" and last.device==0)
        press("ENTER")
        tick(12.1)
        shot("timeout")
        assert(shots.timeout:find("Try again",1,true))
        press("DOWN") press("ENTER")
        shot("manual")
        assert(not shots.manual:find("Try again",1,true))
        "#,
    );
}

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
        -- The new #0C0F16 background is submitted in linear RGB.
        assert(math.abs(tonumber(red)-.003677)<.00001)
        assert(math.abs(tonumber(green)-.004777)<.00001)
        assert(math.abs(tonumber(blue)-.008023)<.00001)
        unload()
        "#,
    )
    .set_name("stable_phone_surface.luau")
    .exec()
    .unwrap();
}

#[test]
fn no_phone_surface_does_not_show_a_tile_or_overlay() {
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
        for _=1,6 do press("DOWN") end
        press("ENTER") press("DOWN") press("ENTER")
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
        assert(vise.storage.get("spotify_volume")=="95")
        press(nil,"A")
        assert(volume_command().value==0)
        assert(vise.storage.get("spotify_volume")=="95" and vise.storage.get("spotify_radioMuted")=="on")
        shot("muted")
        assert(shots.muted:find("0%",1,true))
        press(nil,"A")
        assert(volume_command().value==95 and vise.storage.get("spotify_radioMuted")=="off")
        reply({volumeSample=true,service="spotify",clientVolume=20,clientVolumeStep=10})
        press(nil,"DPAD_LEFT")
        assert(volume_command().value==90 and vise.storage.get("spotify_volume")=="90")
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
fn closed_phone_shortcuts_recover_and_deduplicate_both_input_sources() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(
        r#"
        vise.storage.set("shortcutKey4","71")
        vise.storage.set("shortcutKey6","75")
        vise.storage.set("shortcutKey8","74")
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
        tile.on_open()
        tick(.3)
        local before=#history
        press(71) shortcut(4,71)
        assert(#history==before)
        vise.gameui.phone.is_open=function() return false end
        tick(.016)
        assert(input_lease==false and last.cmd=="bindings" and last.keys[4]==71)
        before=#history
        press(71)
        assert(last.cmd=="toggle")
        shortcut(4,71)
        assert(#history==before+1)
        shortcut(6,75)
        press(75)
        assert(last.cmd=="next" and #history==before+2)
        shortcut(8,71)
        assert(#history==before+2, "discard delayed events from an old binding")
        press(74) shortcut(8,74)
        assert(#history==before+3 and last.cmd=="direct_output" and last.value)
        reply({service="spotify",seq=last.seq,outputDirect=true})
        press(74)
        assert(last.cmd=="direct_output" and last.value==false)
        reply({services={"spotify"},selected="spotify"})
        assert(last.cmd=="bindings" and last.keys[6]==75)
        unload()
        "#,
    )
    .exec()
    .unwrap();
}

#[test]
fn successful_tune_ignores_a_late_direct_confirmation() {
    let lua = Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load("vise.storage.set('shortcutKey3','84'); vise.storage.set('shortcutKey8','74')")
        .exec()
        .unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau"))
        .exec()
        .unwrap();
    lua.load(
        r#"
        tick(.1)
        reply({services={"spotify"},selected="spotify"})
        shortcut(8)
        local old=last.seq
        shortcut(3)
        reply({service="spotify",seq=last.seq,tuneFinished=true,outputDirect=false})
        reply({service="spotify",seq=old,outputDirect=true})
        shortcut(8)
        assert(last.cmd=="direct_output" and last.value==true)
        unload()
        "#,
    )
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
        assert(vise.storage.get("spotify_animations")=="off")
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

#[test]
fn duo_radio_button_retries_tuning_and_keeps_direct_off() {
    run_player_test(r#"
        reply({state=true, service="spotify", ready=true, routed=false, playing=false})
        press("DOWN") press("DOWN") press("LEFT") press("ENTER")
        assert(last.cmd=="tune_radio")
        local seq=last.seq
        press("ENTER")
        assert(last.seq==seq)
        reply({service="spotify",seq=seq,tuneFinished=true,ok=false})
        press("ENTER")
        assert(last.cmd=="tune_radio" and last.seq>seq)
        local retry=last.seq
        reply({service="spotify",seq=retry,tuneRadio=true})
        tick(.02)
        assert(last.cmd=="station_step" and last.phase==1)
        reply({service="spotify",seq=retry,tuneFinished=true,outputDirect=false})
        reply({service="spotify",state=true,routed=true,title="Band",playing=true})
        shot("radio")
        assert(shots.radio:find("On air",1,true))
        for _,cmd in ipairs(history) do assert(cmd.cmd~="direct_output") end
    "#);
}

#[test]
fn glass_themes_history_and_favorite_follow_current_player() {
    run_player_test(r#"
        reply({state=true, service="spotify", title="First", artist="Band", playing=true, tint={210,120,33}})
        reply({state=true, service="spotify", title="Second", artist="Band", playing=true})
        press("UP") press("UP") press("ENTER")
        press("ENTER") press("DOWN") press("ENTER")
        shot("history")
        assert(shots.history:find("First",1,true) and shots.history:find("Second",1,true))
        press("BACKSPACE") press("UP") press("ENTER")
        assert(last.cmd=="favorite" and last.title=="Second" and last.service=="spotify")
        reply({service="spotify",seq=last.seq,favoriteResult=true,ok=false})
        shot("unsupported")
        assert(shots.unsupported:find("Favorite unavailable",1,true))
        press("UP") press("UP") press("ENTER")
        press("DOWN") press("DOWN") press("ENTER")
        press("DOWN") press("ENTER")
        assert(vise.storage.get("spotify_theme")=="AMOLED")
        shot("black")
        assert(not shots.black:find("glass-spotify.png",1,true))
        reply({services={"spotify","yandex"},selected="yandex"})
        shot("other")
        assert(shots.other:find("glass-yandex.png",1,true))
        reply({services={"spotify","yandex"},selected="spotify"})
        shot("returned")
        assert(not shots.returned:find("glass-spotify.png",1,true))
    "#);
}

#[test]
fn favorite_button_deduplicates_and_ignores_stale_replies() {
    run_player_test(r#"
        press("UP") press("UP") press("RIGHT") press("ENTER")
        assert(last.cmd=="favorite" and last.title=="Original" and last.artist=="Band")
        local first=last.seq
        press("ENTER")
        assert(last.seq==first)
        track(2500,"New")
        reply({service="spotify",seq=first,favoriteResult=true,status="saved",ok=true})
        shot("changed")
        assert(shots.changed:find("heart.png",1,true) and not shots.changed:find("liked.png",1,true))
        press("ENTER")
        assert(last.cmd=="favorite" and last.title=="New")
        local second=last.seq
        reply({service="spotify",seq=first,favoriteResult=true,status="saved",ok=true})
        shot("stale")
        assert(not shots.stale:find("liked.png",1,true))
        reply({service="spotify",seq=second,favoriteResult=true,status="already",ok=true})
        shot("saved")
        assert(shots.saved:find("liked.png",1,true))
        press("ENTER")
        assert(last.seq==second)
        reply({services={"spotify","yandex"},selected="yandex"})
        shot("other")
        assert(not shots.other:find("liked.png",1,true))
    "#);
}

#[test]
fn duo_favorite_requires_confirmation_and_can_retry_after_timeout() {
    run_player_test(r#"
        reply({services={"spotify","yandex"},selected="yandex"})
        reply({service="yandex",state=true,title="Лето",artist="Группа",desktop=true})
        tick(.3)
        press(nil,"DPAD_UP") press(nil,"DPAD_UP")
        press(nil,"DPAD_RIGHT") press(nil,"DPAD_RIGHT") press(nil,"A")
        assert(last.cmd=="favorite" and last.title=="Лето" and last.service=="yandex")
        reply({service="yandex",seq=last.seq,favoriteResult=true,status="sent",ok=true})
        shot("sent")
        assert(shots.sent:find("Sent to player",1,true) and not shots.sent:find("liked.png",1,true))
        press("ENTER")
        local seq=last.seq
        tick(5.2)
        press("ENTER")
        assert(last.cmd=="favorite" and last.seq>seq)
        reply({service="yandex",seq=last.seq,favoriteResult=true,status="saved",ok=true})
        shot("yes")
        assert(shots.yes:find("liked.png",1,true))
    "#);
}

#[test]
fn alternate_themes_have_distinct_controls_and_keep_album_art() {
    for theme in ["Classic","AMOLED"] {
        let lua=Lua::new();
        lua.load(include_str!("harness.luau")).exec().unwrap();
        lua.load(format!("vise.storage.set('spotify_theme','{theme}')")).exec().unwrap();
        lua.load(include_str!("../scripts/carbon_vi.luau")).exec().unwrap();
        lua.load(r#"
            tick(.1)
            reply({services={"spotify"},selected="spotify"})
            tick(1.6) tile.on_open() tick(.3)
            reply({service="spotify",state=true,desktop=true,title="Test",cover="sample.jpg"})
            shot("player")
            assert(shots.player:find("sample.jpg",1,true))
            assert(not shots.player:find("glass-",1,true))
            press("RIGHT") press("ENTER")
            assert(last.cmd=="next")
            press("UP") press("UP") press("ENTER")
            shot("menu")
            assert(shots.menu:find("Appearance",1,true))
            assert(not shots.menu:find("glass-menu",1,true))
            unload()
        "#).exec().unwrap();
    }
}

#[test]
fn sleep_timer_fires_once_with_closed_phone_and_autoplay_is_per_service() {
    run_player_test(r#"
        press("UP") press("UP") press("ENTER")
        press("DOWN") press("ENTER") press("ENTER")
        assert(vise.storage.get("spotify_autoplay")=="off")
        assert(last.cmd=="preferences" and last.autoplay==2)
        press("DOWN") press("ENTER") press("DOWN") press("ENTER")
        press("BACKSPACE")
        skip_render=true
        local function pauses()
            local count=0
            for _,p in ipairs(history) do
                if p.cmd=="pause" and p.service=="spotify" then count+=1 end
            end
            return count
        end
        tick(899)
        assert(pauses()==0)
        tick(2)
        assert(pauses()==1)
        tick(12)
        assert(pauses()==1)
    "#);
}

#[test]
fn automatic_detection_respects_manual_selection() {
    run_player_test(r#"
        local both={"spotify","yandex"}
        reply({services=both,selected="spotify"})
        reply({service="spotify",detected="yandex"})
        assert(last.cmd~="select_player")
        press("UP") press("UP") press("RIGHT") press("ENTER")
        press("DOWN") press("DOWN") press("ENTER") press("DOWN") press("DOWN") press("ENTER")
        assert(vise.storage.get("follow")=="on")
        press("BACKSPACE") press("BACKSPACE")
        reply({service="spotify",detected="yandex"})
        assert(last.cmd=="select_player" and last.value=="yandex")
        reply({services=both,selected="yandex"})
        tick(.3)
        press("UP") press("UP") press("ENTER")
        assert(last.cmd=="select_player" and last.value=="spotify")
        reply({services=both,selected="spotify"})
        reply({service="spotify",detected="yandex"})
        assert(last.cmd~="select_player")
    "#);
}

#[test]
fn syncs_only_current_services_volume_in_radio_and_direct() {
    run_player_test(r#"
        for _,cmd in ipairs(history) do
            assert(cmd.cmd~="volume", "opening must not change the app volume")
        end
        reply({volumeSample=true,service="spotify",seq=last.seq,clientVolume=37,nativeVolume=true})
        shot("synced")
        assert(shots.synced:find("37%",1,true))
        press("DOWN") press("RIGHT")
        assert(last.cmd=="volume" and last.value==42)
        local changed=last.seq
        reply({volumeSample=true,service="spotify",seq=changed-1,clientVolume=37})
        shot("still_42")
        assert(shots.still_42:find("42%",1,true))
        reply({volumeSample=true,service="spotify",seq=changed,clientVolume=42,nativeVolume=true})
        press("DOWN") press("RIGHT") press("ENTER")
        local output=if last.cmd=="state" then history[#history-1] else last
        assert(output.cmd=="direct_output" and output.value)
        reply({service="spotify",seq=output.seq,outputDirect=true})
        press("UP") press("LEFT")
        assert(last.cmd=="volume" and last.value==37)
        reply({volumeSample=true,service="spotify",seq=last.seq,clientVolume=23,nativeVolume=false})
        shot("direct")
        assert(shots.direct:find("23%",1,true) and shots.direct:find("App mixer",1,true))
        press("ENTER")
        assert(last.cmd=="volume" and last.value==0)
        press("ENTER")
        assert(last.cmd=="volume" and last.value==23)
        reply({services={"spotify","yandex"},selected="yandex",direct=true})
        assert(last.cmd=="volume_read")
        reply({volumeSample=true,service="yandex",seq=last.seq,clientVolume=61,nativeVolume=true})
        reply({volumeSample=true,service="spotify",seq=last.seq+3,clientVolume=77})
        shot("other")
        assert(shots.other:find("61%",1,true))
    "#);
}

#[test]
fn desktop_changes_are_not_echoed_and_old_route_samples_are_ignored() {
    run_player_test(r#"
        local function sample(seq,level)
            reply({service="spotify",volumeSample=true,clientVolume=level,nativeVolume=true,seq=seq})
        end
        sample(last.seq,32)
        sample(last.seq+1,0)
        assert(vise.storage.get("spotify_volume")=="32")
        for _,cmd in ipairs(history) do assert(cmd.cmd~="volume") end
        press("DOWN") press("ENTER")
        assert(last.cmd=="volume" and last.value==32)
        local before=last.seq
        press("DOWN") press("RIGHT") press("ENTER")
        sample(before,90)
        shot("route")
        assert(shots.route:find("32%",1,true))
        sample(last.seq,58)
        shot("new")
        assert(shots.new:find("58%",1,true))
        assert(vise.storage.get("spotify_volume")=="58")
    "#)
}

#[test]
fn paused_player_can_start_without_selecting_direct() {
    run_player_test(r#"
        reply({state=true, service="spotify", cold=true, tuned=true, playing=false,
            desktop=true, can_play=false, title="Original"})
        shot("cold")
        assert(shots.cold:find("Press Play",1,true))
        press("ENTER")
        assert(last.cmd=="toggle" and last.play)
        reply({service="spotify",startingRadio=true,seq=last.seq})
        tick(.3)
        reply({state=true,service="spotify",tuned=true,routed=true,playing=true,title="Original"})
        tick(3)
        shot("onair")
        assert(shots.onair:find("On air",1,true))
        assert(not shots.onair:find("Start the track",1,true))
        for _,cmd in ipairs(history) do assert(cmd.cmd~="direct_output") end
    "#);
}

#[test]
fn play_button_sends_desired_state_and_mute_is_visible() {
    run_player_test(r#"
        press("ENTER")
        assert(last.cmd=="toggle" and last.play==true)
        reply({state=true, service="spotify", routed=true, playing=true, title="Original"})
        press("ENTER")
        assert(last.cmd=="toggle" and last.play==false)
        press("DOWN") press("ENTER")
        shot("muted_status")
        assert(shots.muted_status:find("Muted",1,true))
    "#);
}

#[test]
fn cover_refresh_without_a_title_change_and_timeout_on_missing_response() {
    run_player_test(r#"
        reply({service="spotify",state=true,title="Original",artist="Band",cover="fresh.png"})
        shot("fresh")
        assert(shots.fresh:find("fresh.png",1,true))
        assert(not shots.fresh:find("old.jpg",1,true))
        reply({service="spotify",state=true,title="Second",artist="Band",cover=""})
        shot("fallback")
        assert(shots.fallback:find("glass-disc-spotify.png",1,true))
        assert(not shots.fallback:find("fresh.png",1,true))
        press("DOWN") press("DOWN") press("LEFT") press("ENTER")
        assert(last.cmd=="tune_radio")
        local seq=last.seq
        tick(5.2)
        press("ENTER")
        assert(last.seq>seq and last.cmd=="tune_radio")
    "#);
}

#[test]
fn official_vise_uses_calibrated_phone_and_releases_input() {
    let lua=Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(r#"
        vise.ui.glass_begin=nil
        vise.ui.glass_debug=nil
        vise.ui.glass_end=nil
        local p=vise.gameui.phone
        opened=true
        p.is_open=function()return opened end
        p.screen_rect=function()return .60,.20,.20,.60 end
        p.overlay_set=function(id,on) assert(id==5) claimed=on end
        p.screen_state=function()return {overlay_token=5} end
        p.set_inputs=nil
        vise.ui.push_clip_rect=function(x,y,w,h)
            if not clip then clip={x,y,w,h} end
        end
    "#).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau")).exec().unwrap();
    lua.load(r#"
        tick(.1)
        reply({services={"spotify","yandex"},selected="spotify"})
        tick(1.6)
        assert(tile and tile.label=="Carbon VI" and not clip)
        tile.on_open()
        tick(.4)
        shot("official")
        assert(clip[1]==1152 and clip[2]==216 and clip[3]==384 and clip[4]==648)
        assert(shots.official:find("Spotify",1,true))
        assert(claimed and input_lease and not glass_frames)
        press("RIGHT") press("ENTER")
        assert(last.cmd=="next")
        opened=false
        tick(.1)
        assert(not input_lease and not claimed)
        unload()
    "#).exec().unwrap();
}

#[test]
fn official_vise_f8_works_even_when_suspect_has_no_phone_events() {
    let lua=Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(r#"
        vise.ui.glass_begin=nil
        vise.gameui.phone.screen_rect=function()return nil end
        vise.gameui.phone.is_open=function()return false end
        vise.gameui.phone.selected_app=function()return false end
        require("game_ui").phone.app=function()return nil,"not_supported" end
    "#).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau")).exec().unwrap();
    lua.load(r#"
        tick(.1)
        reply({services={"spotify","yandex"},selected="yandex"})
        tick(1.6)
        assert(not tile and not input_lease)
        press("F8")
        tick(2)
        shot("standalone")
        assert(shots.standalone:find("Yandex Music",1,true))
        assert(input_lease)
        press("F8")
        assert(not input_lease)
        unload()
    "#).exec().unwrap();
}

#[test]
fn selectable_icon_works_without_app_poll() {
    let lua=Lua::new();
    lua.load(include_str!("harness.luau")).exec().unwrap();
    lua.load(r#"
        vise.ui.glass_begin=nil
        vise.gameui.phone.screen_rect=function()return .6,.1,.2,.6 end
        vise.gameui.phone.selected_app=function()return {id=5} end
        local p=require("game_ui").phone
        local register=p.app
        p.app=function(o)
            if o.on_open then return nil,"not_supported" end
            return register(o)
        end
    "#).exec().unwrap();
    lua.load(include_str!("../scripts/carbon_vi.luau")).exec().unwrap();
    lua.load(r#"
        tick(.1)
        reply({services={"spotify"},selected="spotify"})
        tick(1.6)
        assert(tile and not tile.on_open)
        press("ENTER")
        tick(.35)
        assert(input_lease)
        press("BACKSPACE")
        assert(not input_lease)
        unload()
    "#).exec().unwrap();
}
