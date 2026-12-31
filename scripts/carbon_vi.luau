-- Carbon VI. VISE phone glue and drawing helpers adapted from LimPack (MIT).
local GameUI = require("game_ui")
local DIR = "carbon_vi/"
local visible, clock, poll = false,0,0
local glass_supported=type(vise.ui.glass_begin)=="function" and
    type(vise.ui.glass_end)=="function" and type(vise.ui.glass_debug)=="function"
local phone_api=vise.gameui and vise.gameui.phone
local stock_screen=not glass_supported and phone_api and type(phone_api.screen_rect)=="function"
    and type(vise.ui.viewport_size)=="function"
local standalone=false
local phone_unavailable=false
local pixel_fonts=stock_screen and type(vise.ui.draw_text_px)=="function" and type(vise.ui.measure_text_px)=="function"
-- Phone Glass samples the overlay target as linear color in the phone
-- material. Convert sRGB design colors before submitting them to VISE.
local function linear(channel)
    local value=channel/255
    if stock_screen then return value end
    return if value<=.04045 then value/12.92 else ((value+.055)/1.055)^2.4
end
local function color(r,g,b)
    return {linear(r),linear(g),linear(b),1}
end
local WHITE=color(255,255,255)
local BLACK=color(0,0,0)
local BG=color(12,15,22)
local GREY=color(218,229,245)
local TRACK={1,1,1,.25}
local GLASS={.13,.17,.28,.46}
local SHINE={1,1,1,.12}
local INK=color(18,30,51)
local themes={
    spotify={accent=color(117,255,210),tint=color(23,78,79)},
    yandex={accent=color(255,220,123),tint=color(90,53,60)},
}
local theme=themes.spotify
local ACC=theme.accent
local selecting=nil
local animations=not (vise.storage and vise.storage.get("animations")=="off")
local st, services, service, at = {},{},"",0
local last_track_at=-10
local switching
local pending_seek
local cover_at,title_at,transport_at=-10,-10,-10
local transport_id
local notice, untilTime, serial = "",0,0
local view = {kind="player"}
local stack={}
local native_page=false
local language_mode=if vise.storage then vise.storage.get("language") else nil
if language_mode~="en" and language_mode~="ru" then language_mode="auto" end
local system_language="en"
local language=if language_mode=="ru" then "ru" else "en"
local radio_volume=if vise.storage then tonumber(vise.storage.get("volume")) or 100 else 100
radio_volume=math.clamp(radio_volume,0,100)
local muted=vise.storage and vise.storage.get("radioMuted")=="on" or false
local previous_volume=if radio_volume>0 then radio_volume else 65
local direct_allowed=not (vise.storage and vise.storage.get("directMode")=="off")
local direct_active=false
local output_seq=nil
-- Keep action IDs so existing keyboard shortcuts survive the update.
local bindings={0}
for i=2,8 do
    local key=vise.storage and tonumber(vise.storage.get("shortcutKey"..i))
    bindings[i]=if key and key%1==0 and ((key>=65 and key<=90) or (key>=48 and key<=57)) then key else 0
end
local output_bound=false
local volume_seq,volume_kind,wake_until=0,nil,nil
local next_volume=0
local remembered={}
local function pref(key,default)
    local value=vise.storage and vise.storage.get(key)
    return if value and value~="" then value else default
end
local function remember(key,value)
    if vise.storage then vise.storage.set(key,value) end
end
local function setting(name,default)
    return pref(service.."_"..name,default)
end
local function save(name,value)
    remember(service.."_"..name,value)
end
local appearance="Glass"
local palette=nil
local autoplay=true
local follow=pref("follow","off")=="on"
local detect_at,manual_until=0,0
local sleep_at=nil
local recent={}
local function record_track(p)
    if not p.playing or not p.title or p.title=="" then return end
    local artist=p.artist or ""
    if #p.title+#artist>1024 then return end
    for i,entry in ipairs(recent) do
        if entry.title==p.title and entry.artist==artist then
            if i==1 then return end
            table.remove(recent,i)
            break
        end
    end
    table.insert(recent,1,{title=p.title,artist=artist,op="recent"})
    recent[16]=nil
end
local function load_preferences()
    autoplay=setting("autoplay","on")=="on"
    appearance=setting("theme","Glass")
    direct_allowed=setting("directMode",pref("directMode","on"))~="off"
    animations=setting("animations",pref("animations","on"))~="off"
    palette=nil
    recent=remembered[service.."_tracks"] or {}
    remembered[service.."_tracks"]=recent
end

local tune_seq,tune_pending,tune_deadline=nil,nil,0
local cancel_tuning=false
local function L(en,ru)
    return if language=="ru" then ru else en
end
local function provider(id)
    return if (id or service)=="yandex" then L("Yandex Music","Яндекс Музыка") else "Spotify"
end
local function change_language(value)
    language_mode=value
    language=if value=="auto" then system_language else value
    if vise.storage then vise.storage.set("language",value) end
end
local targets={}
local target_view=nil
local collecting=false
local function hotspot(x,y,w,h,action,id,adjust,index)
    if collecting then table.insert(targets,{x=x,y=y,w=w,h=h,action=action,id=id,adjust=adjust,index=index}) end
end
local page_focus=nil
local EN_MESSAGES={
    ["Выберите радио Carbon VI"]="Select Carbon VI on the radio",
    ["Включите мод Carbon VI"]="Enable the Carbon VI mod",
    ["Радио ещё не готово"]="Radio is starting",
    ["Ожидание звука радио"]="Waiting for radio audio",
    ["Выберите Carbon VI в колесе радио"]="Select Carbon VI in the radio wheel",
    ["Обновите мод Carbon VI"]="Update the Carbon VI mod",
    ["Запустите плеер на ПК"]="Open the desktop player",
    ["Плеер занят"]="Player busy",
    ["Команда недоступна"]="Control unavailable",
    ["Spotify занят, попробуй ещё раз"]="Spotify is busy. Try again",
    ["Команда недоступна в Spotify"]="Control unavailable in Spotify"
}
local function say(msg)
    if type(msg)~="string" then return end
    notice,untilTime=if language=="en" then EN_MESSAGES[msg] or msg else msg,clock+2.7
end
local function send(cmd,extra)
    local p=extra or {}
    serial+=1
    p.cmd,p.service,p.seq=cmd,service,serial
    vise.events.emit("carbon:cmd",p)
    return serial
end
local function sync_preferences()
    send("preferences",{screen=stock_screen==true,autoplay=(if pref("spotify_autoplay","on")=="on" then 1 else 0)
        +(if pref("yandex_autoplay","on")=="on" then 2 else 0)})
end
local function send_volume()
    save("volume",tostring(radio_volume))
    save("radioMuted",if muted then "on" else "off")
    volume_seq=send("volume",{value=if muted then 0 else radio_volume})
    next_volume=clock+.40
    remembered[service]={level=radio_volume,muted=muted,previous=previous_volume}
end
local function adjust_volume(value)
    if radio_volume>0 then previous_volume=radio_volume end
    radio_volume=math.clamp(value,0,100)
    muted=false

    send_volume()
end
local function toggle_mute()
    if radio_volume==0 then adjust_volume(previous_volume) return end
    muted=not muted

    send_volume()
end
local function send_bindings()
    local keys=table.clone(bindings)
    if not direct_allowed then keys[8]=0 end
    -- Register keys with VISE before closing the app, even if one is still held.
    for _,key in ipairs(keys) do
        if key~=0 then vise.input.just_pressed(key) end
    end
    send("bindings",{keys=keys})
end
local function set_direct(active)
    if active and not direct_allowed then
        say(L("Allow Direct in Settings","Включи режим в настройках"))
        return
    end
    if active==direct_active then return end
    cancel_tuning=tune_pending~=nil
    tune_seq,tune_pending=nil,nil
    direct_active=active
    output_seq=send("direct_output",{value=active})
    volume_seq=output_seq
    poll=0
end
local function request_radio()
    if tune_seq or selecting then return end
    notice,untilTime="",0
    tune_seq=send("tune_radio")
    tune_deadline=clock+5
    poll=.25
end
local function reset()
    stack={}
    view={kind="player"}
end
local function back()
    view=table.remove(stack)
end
local function list(title,rows)
    table.insert(stack,view)
    view={kind="list",title=title,rows=rows,sel=1}
end
local function list_start(v)
    return math.max(1,math.min(v.sel-3,#v.rows-6))
end
local function toggle()
    transport_id,transport_at="play",clock
    -- The radio may have started while this frame still shows a Play icon.
    if not direct_active and st.can_play==false and st.playing then
        send("pause")
    else
        send("toggle",if st.playing~=nil then {play=not st.playing} else nil)
    end
    poll=.13
end
local function same_track(a,b)
    if a.id and a.id~="" and b.id and b.id~="" then return a.id==b.id end
    return a.title==b.title and (not a.artist or not b.artist or a.artist==b.artist)
end
-- Transient feedback for the displayed song only. The desktop app owns the library.
local liking,liked,favorite_notice=nil,false,nil
local function favorite_message(msg)
    say(msg)
    favorite_notice=untilTime
end
local function favorite()
    if selecting or switching or not st.title or st.title=="" then
        say(L("No track","Нет трека"))
    elseif liked then
        favorite_message(L("Already in favorites","Уже в избранном"))
    elseif not liking then
        local title,artist=st.title,st.artist or ""
        liking={title=title,artist=artist,untilTime=clock+5,seq=send("favorite",{title=title,artist=artist})}
        favorite_message(L("Adding…","Добавляю…"))
    end
end
local function clear_favorite()
    if favorite_notice==untilTime then untilTime=0 end
    liking,liked,favorite_notice=nil,false,nil
end
local function switch(cmd)
    clear_favorite()
    pending_seek=nil
    transport_id,transport_at=cmd,clock
    switching={seq=send(cmd),old=st,progress=st.progress or 0,untilTime=clock+3.3}
    poll=.10
end
local function playback_mode(cmd)
    transport_id,transport_at=cmd,clock
    send(cmd)
    poll=.12
end
local function choose_service(id,manual)
    if manual then manual_until=clock+30 detect_at=manual_until end
    if id==service or selecting or not table.find(services,id) then return end
    reset()
    cancel_tuning=tune_pending~=nil
    tune_seq,tune_pending=nil,nil
    selecting=clock+8
    send("select_player",{value=id})
end
vise.events.on("carbon:reply",function(p)
    if p.services then
        services=p.services
        if p.language=="ru" or p.language=="en" then
            system_language=p.language
            if language_mode=="auto" then language=system_language end
        end
        local old=service
        if p.selected and table.find(services,p.selected) then service=p.selected
        elseif not table.find(services,service) then service=services[1] or "" end
        if service~=old then
            clear_favorite()
            load_preferences()
            local saved=remembered[service]
            local old_level=if old=="" then radio_volume else 100
            radio_volume=if saved then saved.level else math.clamp(tonumber(setting("volume","")) or old_level,0,100)
            muted=if saved then saved.muted else setting("radioMuted",if old=="" and muted then "on" else "off")=="on"
            previous_volume=if saved then saved.previous else (if radio_volume>0 then radio_volume else 65)
            tune_seq,tune_pending=nil,nil
            volume_kind,wake_until=nil,nil
            theme=themes[service] or themes.spotify
            ACC=theme.accent
            st,at,last_track_at={},clock,-10
            pending_seek,switching,output_seq=nil,nil,nil
            notice,untilTime="",0
        end
        if p.direct~=nil and not output_seq then direct_active=p.direct end
        if selecting then
            selecting=nil
            if p.selectionFailed then
                say(L("Could not switch player","Не удалось сменить плеер"))
            end
        end
        if service~="" then
            if direct_active and not direct_allowed then set_direct(false) end
            sync_preferences()
            -- A new native input worker starts without any saved shortcuts.
            send_bindings()
            if not output_bound or service~=old then
                volume_seq=send("volume_read")
                next_volume=clock+.5
                output_bound=true
            end
        end
        poll=0
        return
    end
    if p.service~=service then return end
    if p.recent then record_track(p) return end
    if p.detected then
        if follow and clock>=manual_until and not selecting and not tune_seq and not output_seq and not switching
            and view.kind=="player" and #services>1 then choose_service(p.detected,false) end
        return
    end
    if p.favoriteResult then
        if not liking or p.seq~=liking.seq or not same_track(liking,st) then return end
        liking=nil
        liked=p.status=="saved" or p.status=="already"
        favorite_message(if p.status=="already" then L("Already in favorites","Уже в избранном")
            elseif liked then L("Added to favorites","В избранном")
            elseif p.status=="changed" then L("Track changed","Трек сменился")
            elseif p.status=="busy" then L("Try again","Попробуй ещё раз")
            elseif p.ok then L("Sent to player","Запрос отправлен")
            else L("Favorite unavailable","Лайк недоступен"))
        return
    end
    if p.volumeSample then
        if type(p.seq)~="number" or p.seq<volume_seq then return end
        volume_seq=p.seq
        if type(p.clientVolume)~="number" then
            volume_kind="waiting"
            return
        end
        volume_kind=if p.nativeVolume then "app" else "mixer"
        local level=math.clamp(math.floor(p.clientVolume+.5),0,100)
        if level>0 then
            radio_volume,previous_volume,muted=level,level,false
        else
            muted=true
        end
        -- Keep the last audible level for unmute across restarts without
        -- sending desktop volume changes back to the player.
        local audible=tostring(if radio_volume>0 then radio_volume else previous_volume)
        if setting("volume","")~=audible then save("volume",audible) end
        local silent=if muted then "on" else "off"
        if setting("radioMuted","")~=silent then save("radioMuted",silent) end
        remembered[service]={level=radio_volume,muted=muted,previous=previous_volume}
        return
    end
    if p.startingRadio then
        wake_until=clock+2.6
        poll=.16
        return
    end
    if p.tuneRadio then
        if p.seq==tune_seq then tune_pending={next=clock,phase=1} end
        return
    end
    if p.stationStep~=nil then
        if tune_pending and p.seq==tune_pending.step then
            tune_pending=nil
            if p.stationStep==0 then
                vise.log("Carbon VI: the vehicle did not accept the station request")
            end
        end
        return
    end
    if p.tuneFinished then
        if p.seq~=tune_seq then return end
        cancel_tuning=tune_pending~=nil
        tune_seq,tune_pending=nil,nil
        if p.ok==false then
            say(p.msg)
            vise.log("Carbon VI: the game did not confirm the requested station")
        else
            direct_active=false
            output_seq=nil
            poll=0
        end
        return
    end
    if p.outputDirect~=nil then
        if output_seq and p.seq==output_seq then
            output_seq=nil
            direct_active=p.outputDirect
            if p.msg then say(p.msg) end
        end
        return
    end
    if p.state then
        if p.routed or not p.tuned or direct_active then wake_until=nil end
        local known=p.title and #p.title>0
        if not known and not switching and st.title and #st.title>0 and clock-last_track_at<2 then
            p.title,p.artist,p.cover=st.title,st.artist,st.cover
            -- An active radio route does not imply that Spotify is playing.
            p.playing=st.playing
            p.shuffle,p.repeatMode=st.shuffle,st.repeatMode
            p.duration,p.progress=st.duration,st.progress
            if p.playing and (p.duration or 0)>0 then
                p.progress=math.min(p.duration,(p.progress or 0)+(clock-at)*1000)
            end
        elseif known then
            last_track_at=clock
            record_track(p)
            if not same_track(st,p) then title_at=clock palette=nil end
            if p.tint and #p.tint==3 then
                local c=color(p.tint[1],p.tint[2],p.tint[3])
                palette={c[1],c[2],c[3],.22}
            end
        end
        if not known and (not p.title or p.title=="") then palette=nil end
        if p.cover and p.cover~="" and p.cover~=st.cover then cover_at=clock end
        if p.timing==false then p.progress,p.duration=0,0 end
        if switching and known then
            local restarted=(p.duration or 0)>0 and p.progress~=nil and switching.progress>1500
                and p.progress+1200<switching.progress
            if not same_track(switching.old,p) or restarted then switching=nil end
        end
        if pending_seek and (not same_track(st,p) or (p.duration or 0)<=0
            or math.abs((p.progress or 0)-pending_seek.value)<1500) then
            pending_seek=nil
        end
        if not same_track(st,p) then clear_favorite() end
        st,at=p,clock
        return
    end
    if switching and p.seq==switching.seq and p.ok==false then switching=nil end
    if pending_seek and p.seq==pending_seek.seq and p.ok==false then pending_seek=nil end
    if p.msg then say(p.msg) end
end)
local PAD_MASK={DPAD_UP=1,DPAD_DOWN=2,DPAD_LEFT=4,DPAD_RIGHT=8,A=4096,B=8192}
local pad={connected=false,buttons=0,edges={}}
local function held(bitmap,mask) return math.floor(bitmap/mask)%2==1 end
local controls_keys={"LEFT","UP","RIGHT","DOWN","ENTER","ESCAPE","BACKSPACE","R"}
local key_mask={}
for i,key in ipairs(controls_keys) do key_mask[key]=2^(i-1) end
local keys_native={active=false,held=0,edges={}}
vise.events.on("carbon:keys",function(p)
    keys_native.active=p.active==true
    keys_native.held=p.held or 0
    if not keys_native.active then keys_native.edges={} return end
    for key,mask in pairs(key_mask) do
        if held(p.pressed or 0,mask) then keys_native.edges[key]=true end
    end
end)
local key_sources={}
local function key_pressed(k)
    local native=keys_native.active and keys_native.edges[k]
    local raw=vise.input.just_pressed(k)
        or (k=="ENTER" and (vise.input.just_pressed("SHIFT") or vise.input.just_pressed("SPACE")))
    if not native and not raw then return false end
    local source=if native then 1 else 2
    local previous=key_sources[k]
    if previous and previous.source~=source and clock-previous.at<.065 then return false end
    key_sources[k]={source=source,at=clock}
    return true
end
local function key_held(k)
    return (keys_native.active and key_mask[k] and held(keys_native.held,key_mask[k]))
        or (vise.input.is_down and vise.input.is_down(k))
end
vise.events.on("carbon:controller",function(p)
    local current=if p.connected then p.buttons or 0 else 0
    if not p.connected then pad.edges={} end
    if p.connected and pad.connected then
        for button,mask in pairs(PAD_MASK) do
            if held(current,mask) and not held(pad.buttons,mask) then pad.edges[button]=true end
        end
    end
    pad.connected,pad.buttons=p.connected,current
end)
local function pad_pressed(button)
    if pad.connected and PAD_MASK[button] then return pad.edges[button]==true end
    return vise.input.pad_just_pressed(button)
end
local function confirm_pressed()
    return key_pressed("ENTER") or pad_pressed("A")
end
local function back_pressed()
    return key_pressed("R") or key_pressed("BACKSPACE") or key_pressed("ESCAPE") or pad_pressed("B")
end
-- VISE Phone Glass does not expose Luau's optional utf8 library. App strings
-- and keyboard layouts are valid UTF-8, so group each leading byte with its
-- continuation bytes to preserve characters when editing or shortening text.
local CHARACTER="[^\128-\191][\128-\191]*"
local function characters(s)
    local result={}
    for character in s:gmatch(CHARACTER) do
        table.insert(result,character)
    end
    return result
end
local function position()
    if selecting or switching or (st.duration or 0)<=0 then return 0 end
    if pending_seek then return pending_seek.value end
    return math.min(st.duration or 0,(st.progress or 0)+(if st.playing then (clock-at)*1000 else 0))
end
local function shortcut_title(i)
    if i==2 then return L("Open Carbon VI","Открыть Carbon VI") end
    if i==3 then return L("Auto-tune Carbon VI","Автонастройка радио") end
    if i==4 then return L("Play / Pause","Пауза / Продолжить") end
    if i==5 then return L("Previous track","Предыдущий трек") end
    if i==6 then return L("Next track","Следующий трек") end
    if i==8 then return L("Toggle Direct","Напрямую вкл. / выкл.") end
    return L("Mute / Unmute","Звук вкл. / выкл.")
end
local function keyboard_label(key)
    return if key==0 then L("Not set","Не назначено") else string.char(key)
end
local function open_shortcuts()
    local rows={}
    for i=2,(if direct_allowed then 8 else 7) do
        table.insert(rows,{title=shortcut_title(i),artist=keyboard_label(bindings[i]),op="shortcut",action=i})
    end
    list(L("Keyboard shortcuts","Горячие клавиши"),rows)
end
local function binding_options(item)
    list(shortcut_title(item.action),{
        {title=L("Press a key","Нажать клавишу"),op="capture",artist=keyboard_label(bindings[item.action]),action=item.action},
        {title=L("Choose from list","Выбрать из списка"),op="manualBinding",action=item.action},
        {title=L("Clear binding","Снять назначение"),op="bind",value=0,action=item.action},
    })
end
local function binding_choices(item)
    view.hint=nil
    local rows={{title=L("Disabled","Отключено"),value=0}}
    for key=65,90 do table.insert(rows,{title=keyboard_label(key),value=key}) end
    for key=48,57 do table.insert(rows,{title=keyboard_label(key),value=key}) end
    for _,row in ipairs(rows) do
        row.op,row.action="bind",item.action
        if row.value==bindings[item.action] then row.artist=L("Assigned","Назначено") end
    end
    view.rows,view.sel,view.focus=rows,1,nil
end
local function end_capture()
    local capture=view.capture
    if not capture then return end
    send("capture_binding",{id=capture.id,device=0})
    view.capture=nil
end
local capture_serial,capture_cooldown=0,0
local function start_capture(item)
    view.hint=nil
    capture_serial+=1
    view.capture={id=capture_serial,action=item.action,untilTime=clock+12}
    send("capture_binding",{id=capture_serial,device=1})
end
local function set_shortcut(item)
    for i,assigned in ipairs(bindings) do
        if i~=item.action and item.value~=0 and assigned==item.value then
            bindings[i]=0
            if vise.storage then vise.storage.set("shortcutKey"..i,"0") end
        end
    end
    bindings[item.action]=item.value
    if vise.storage then vise.storage.set("shortcutKey"..item.action,tostring(item.value)) end
    send_bindings()
    back()
    for _,row in ipairs(view.rows) do row.artist=keyboard_label(bindings[row.action]) end
end
vise.events.on("carbon:binding",function(p)
    local capture=view.capture
    if not visible or not capture or p.id~=capture.id then return end
    if type(p.value)~="number" or p.value%1~=0 then return end
    if not ((p.value>=65 and p.value<=90) or (p.value>=48 and p.value<=57)) then return end
    end_capture()
    capture_cooldown=clock+.18
    set_shortcut({action=capture.action,value=p.value})
end)
local function open_settings()
    local rows={
        {title=L("My music","Моя музыка"),artist=L("Favorites and history","Избранное и история"),op="library"},
        {title=L("Playback","Воспроизведение"),artist=provider(),op="playback"},
        {title=L("Appearance","Оформление"),artist=appearance,op="appearance"},
        {title=L("Shortcuts","Горячие клавиши"),op="shortcuts"},
        {title=L("Animations","Анимации"),artist=if animations then L("On","Включены") else L("Off","Выключены"),op="animations"},
        {title=L("Allow Direct","Прямой режим"),op="directAllowed"},
        {title=L("Language","Язык"),artist=if language_mode=="auto" then L("System language","Язык системы") elseif language_mode=="en" then "English" else "Русский",op="language"},
    }
    if #services>1 then
        table.insert(rows,1,{title=L("Music service","Источник музыки"),op="services"})
    end
    list(L("Settings","Настройки"),rows)
end
local function select_row(item)
    if not item then return end
    if item.op=="library" then
        local rows={{title=L("Add to favorites","В избранное"),artist=st.title or "",op="favorite"},
            {title=L("Recently played","Недавние треки"),artist=provider().."  ·  "..#recent,op="history"}}
        list(L("My music","Моя музыка"),rows)
        return
    elseif item.op=="favorite" then
        reset()
        favorite()
        return
    elseif item.op=="history" then
        local rows=table.clone(recent)
        if #rows==0 then rows={{title=L("No tracks yet","Здесь пока пусто"),op="recent"}} end
        list(L("Recently played","Недавние треки"),rows)
        return
    elseif item.op=="recent" then return
    elseif item.op=="playback" then
        local rows={
            {title=L("Autoplay on tune-in","Автозапуск радио"),op="autoplay"},
            {title=L("Sleep timer","Таймер сна"),artist=if sleep_at then tostring(math.ceil((sleep_at-clock)/60))..L(" min"," мин") else L("Off","Выключен"),op="timer"},
        }
        if #services>1 then table.insert(rows,{title=L("Follow active player","Автовыбор плеера"),op="follow"}) end
        list(L("Playback","Воспроизведение"),rows)
        view.hint=provider()
        return
    elseif item.op=="follow" then
        follow=not follow
        remember("follow",if follow then "on" else "off")
        detect_at=0
        return
    elseif item.op=="autoplay" then
        autoplay=not autoplay
        save("autoplay",if autoplay then "on" else "off")
        sync_preferences()
        return
    elseif item.op=="timer" then
        local rows={}
        for _,n in ipairs({0,15,30,45,60,90}) do
            table.insert(rows,{title=if n==0 then L("Off","Выключить") else tostring(n)..L(" min"," мин"),op="duration",value=n})
        end
        list(L("Sleep timer","Таймер сна"),rows)
        return
    elseif item.op=="duration" then
        sleep_at=if item.value==0 then nil else clock+item.value*60
        reset()
        say(if sleep_at then L("Timer set","Таймер включён") else L("Timer off","Таймер выключен"))
        return
    elseif item.op=="appearance" then
        local rows={}
        local descriptions={Glass=L("Translucent glass","Прозрачное стекло"),
            AMOLED=L("Black with neon accents","Чёрный с неоновыми акцентами"),
            Classic=L("Vintage stereo","Винтажная стереосистема")}
        for _,name in ipairs({"Glass","AMOLED","Classic"}) do
            table.insert(rows,{title=name,artist=descriptions[name],op="theme",value=name})
        end
        list(L("Appearance","Оформление"),rows)
        view.hint=provider()
        view.sel=table.find({"Glass","AMOLED","Classic"},appearance) or 1
        return
    elseif item.op=="theme" then
        appearance=item.value
        save("theme",appearance)
        reset()
        return
    elseif item.op=="language" then
        list(L("Language","Язык"),{
            {title=L("System language","Язык системы"),op="auto"},
            {title="English",op="en"},
            {title="Русский",op="ru"},
        })
        return
    end
    if item.op=="services" then
        local rows={}
        for _,id in ipairs(services) do
            table.insert(rows,{title=provider(id),op="chooseService",value=id})
        end
        list(L("Music service","Источник музыки"),rows)
        view.sel=table.find(services,service) or 1
        return
    end
    if item.op=="chooseService" then
        reset()
        choose_service(item.value,true)
        return
    end
    if item.op=="animations" then
        animations=not animations
        save("animations",if animations then "on" else "off")
        item.artist=if animations then L("On","Включены") else L("Off","Выключены")
        return
    end
    if item.op=="shortcuts" then open_shortcuts() return end
    if item.op=="directAllowed" then
        direct_allowed=not direct_allowed
        if not direct_allowed then set_direct(false) end
        save("directMode",if direct_allowed then "on" else "off")
        send_bindings()
        return
    end
    if item.op=="shortcut" then binding_options(item) return end
    if item.op=="capture" then start_capture(item) return end
    if item.op=="manualBinding" then binding_choices(item) return end
    if item.op=="bind" then set_shortcut(item) return end
    if item.op=="en" or item.op=="ru" or item.op=="auto" then
        change_language(item.op)
        reset()
        open_settings()
    end
end
local function focus_id()
    if view.focus then return view.focus end
    if view.kind=="list" then return "list"..view.sel end
    return "play"
end
local function focused_target()
    if target_view~=view then return nil end
    local id=focus_id()
    local fallback
    for _,target in ipairs(targets) do
        if target.id==id then return target end
        if target.id and not fallback then fallback=target end
    end
    return fallback
end
local function move_focus(dx,dy)
    local id=focus_id()
    if dy~=0 and view.kind=="list" and id=="list"..view.sel then
        local i=view.sel+dy
        if i>=1 and i<=#view.rows then
            view.sel,view.focus=i,"list"..i
            return
        end
    end
    local from=focused_target()
    if not from then return end
    if dx~=0 and from.adjust then from.adjust(dx) return end

    local x,y=from.x+from.w/2,from.y+from.h/2
    local aim=view.focusX or x
    local next,rank=nil,math.huge
    for _,target in ipairs(targets) do
        if target.id and target~=from then
            local tx,ty=target.x+target.w/2,target.y+target.h/2
            local across,vertical=math.abs(tx-x),math.abs(ty-y)
            local score=math.huge
            if dx~=0 and (tx-x)*dx>.012 and vertical<.031 then
                score=across+vertical*3
            elseif dy~=0 and (ty-y)*dy>.031 then
                score=vertical*20+math.abs(tx-aim)
            end
            if score<rank then next,rank=target,score end
        end
    end
    if next then
        view.focus=next.id
        view.focusX=if dx~=0 then next.x+next.w/2 else aim
        if next.index and view.kind=="list" then view.sel=next.index end
    end
end
local closeApp
local function go_back()
    if #stack>0 then back() else closeApp() end
end
local repeat_at={}
local function directional(key,button)
    local edge=key_pressed(key) or pad_pressed(button)
    local down=key_held(key)
        or (pad.connected and held(pad.buttons,PAD_MASK[button]))
    if edge then repeat_at[key]=clock+.29 return true end
    if not down then repeat_at[key]=nil return false end
    if not repeat_at[key] then repeat_at[key]=clock+.29 return false end
    if clock<repeat_at[key] then return false end
    repeat_at[key]=clock+.115
    return true
end
local function input()
    if clock<capture_cooldown then return end
    if view.capture then
        -- The normal Back binding can be R, which must remain assignable.
        if key_pressed("ESCAPE") or pad_pressed("B") then end_capture() end
        return
    end
    if back_pressed() then go_back() return end
    if selecting then return end
    local left=directional("LEFT","DPAD_LEFT")
    local right=directional("RIGHT","DPAD_RIGHT")
    local up=directional("UP","DPAD_UP")
    local down=directional("DOWN","DPAD_DOWN")
    if up or down then move_focus(0,if down then 1 else -1) return end
    if left or right then move_focus(if right then 1 else -1,0) return end
    if not confirm_pressed() then return end
    if view.kind=="list" and focus_id()=="list"..view.sel then
        if view.rows[view.sel] then select_row(view.rows[view.sel]) end
        return
    end
    local target=focused_target()
    if target and target.action then target.action() end
end
-- is retried every 2 s, not every frame). nil = the overlay's default font.
local F: any = {}
local fonts_h = -1
local fonts_retry = 0.0
local fit_cache: { [string]: { [number]: string } } = {}
local fit_count = 0
local display_glyphs={}
for i,char in ipairs(characters("АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя")) do
    local slot=0xA0+i
    if slot==0xAD then slot=0xE3 end -- Avoid the soft hyphen for Cyrillic Л.
    display_glyphs[char]=string.char(0xC0+math.floor(slot/64),0x80+slot%64)
end
local function display_text(value)
    -- External HUD fonts use real Unicode. The legacy atlas uses custom slots.
    if pixel_fonts then return value end
    return (value:gsub("[\208\209][\128-\191]",display_glyphs)
        :gsub("…","..."):gsub("·","."):gsub("•","."):gsub("—","-"):gsub("–","-"))
end

local function fonts_for(H: number)
    local ok = F.title ~= nil and F.heading ~= nil and F.body ~= nil and F.row ~= nil and F.small ~= nil and F.smallb ~= nil
    if H == fonts_h and (ok or clock < fonts_retry) then
        return F
    end
    local function load(scale: number, bold: boolean?): number?
        local size=math.clamp(math.floor(H*scale+.5),6,128)
        if pixel_fonts then return size+(if bold then 256 else 0) end
        if bold then
            local font=vise.ui.load_font(DIR.."carbon-phone-bold.ttf",size)
            if font then return font end
        end
        return vise.ui.load_font(DIR.."carbon-phone.ttf",size)
    end
    F = {
        title = load(0.040,true),
        heading = load(0.043,true),
        body = load(0.030),
        row = load(0.029),
        small = load(0.022),
        smallb = load(0.025,true),
    }
    fonts_h = H
    fonts_retry = clock + 2.0
    fit_cache = {} -- text widths change with the fonts
    fit_count = 0
    return F
end

local function rect(x: number, y: number, w: number, h: number, c: { number }, r: number?)
    vise.ui.draw_rect(x, y, w, h, c[1], c[2], c[3], c[4], r)
end

local function measure(s,f)
    if pixel_fonts and f then
        local w,h=vise.ui.measure_text_px(s,f%256,if f>=256 then 2 else 0)
        if w and w>0 then return w,h end
        return #characters(s)*(f%256)*.56,f%256
    end
    return vise.ui.measure_text(s,f)
end

-- align: 0 left, 1 centre, 2 right
local function text(x: number, y: number, s: string, c: { number }, f: number?, align: number?, maxw: number?)
    if align == 1 or align == 2 then
        local w = measure(s, f)
        if maxw then w=math.min(w,maxw) end
        x -= if align == 1 then w / 2 else w
    end
    if pixel_fonts and f then
        if vise.ui.draw_text_px(x,y,s,f%256,c[1],c[2],c[3],c[4],if f>=256 then 2 else 0,0) then return end
        f=nil
    end
    vise.ui.draw_text(x, y, s, c[1], c[2], c[3], c[4], f)
end

-- Shorten s with "..." until it fits maxw (never splits a UTF-8 character).
-- Measured once per text and width, then cached (no string building per frame).
local function fit(s: any, f: number?, maxw: number): string
    local t = if type(s) == "string" then s else tostring(s or "")
    t=t:gsub("[%c]", " ")
    t=display_text(t)
    local k = (f or 0) * 100000 + math.floor(maxw)
    local per = fit_cache[t]
    if per ~= nil and per[k] ~= nil then
        return per[k]
    end
    if per == nil then
        if fit_count > 400 then -- songs come and go: keep the cache small
            fit_cache = {}
            fit_count = 0
        end
        per = {}
        fit_cache[t] = per
        fit_count += 1
    end
    local out = t
    -- Leave room for glyph overhang and for VISE's different 3D font scaling.
    local room=maxw*.89
    if measure(t, f) > room then
        local n = #t
        out = ""
        while n > 1 do
            n -= 1
            local nextByte=string.byte(t,n+1) or 0
            while n > 1 and nextByte>=128 and nextByte<=191 do
                n -= 1
                nextByte=string.byte(t,n+1) or 0
            end
            local cand = string.sub(t, 1, n) .. "..."
            if measure(cand, f) <= room then
                out = cand
                break
            end
        end
    end
    per[k] = out
    return out
end

local function mmss(ms: number): string
    local sec = math.max(0, math.floor(ms / 1000))
    return string.format("%d:%02d", sec // 60, sec % 60)
end
local transition_view, transition_at, transition_depth, transition_direction = nil,0,0,1
local function smooth(t)
    local p=math.clamp(t,0,1)
    return p*p*(3-2*p)
end

local title_cache={}
local neon={panel=color(17,19,24),line=color(46,50,59),muted=color(169,177,190),
    spotify=color(90,255,177),yandex=color(255,215,72)}
local stereo={base=color(32,30,29),panel=color(52,49,46),edge=color(96,88,78),
    key=color(71,67,62),screen=color(18,19,18),paper=color(255,241,213),muted=color(208,194,172),
    amber=color(255,185,91),dark=color(83,51,21),red=color(255,101,64)}
local function display(X,Y,W,H)
    local f=fonts_for(H)
    local selected=focus_id()
    local amoled=appearance=="AMOLED"
    local classic=appearance=="Classic"
    local ACC=if classic then stereo.amber elseif amoled then neon[service] or neon.spotify else ACC
    local WHITE=if classic then stereo.paper else WHITE
    local GREY=if classic then stereo.muted elseif amoled then neon.muted else GREY
    local INK=if classic then stereo.screen elseif amoled then BLACK else INK
    local TRACK=if classic then stereo.edge elseif amoled then neon.line else TRACK
    if transition_view~=view then
        transition_direction=if #stack<transition_depth then -1 else 1
        transition_view,transition_at,transition_depth=view,clock,#stack
    end
    local arrival=if animations then 1-smooth((clock-transition_at)/.20) else 0
    if view.kind~="player" then X+=transition_direction*arrival*W*.035 end

    -- All lengths and input targets use the same normalized phone surface.
    local left,right=.078125,.921875
    local content=right-left
    local function box(x,y,w,h,color,r)
        rect(X+x*W,Y+y*H,w*W,h*H,color,r)
    end
    local function dot(x,y,d,color)
        box(x-d/W/2,y-d/H/2,d/W,d/H,color,d*.5)
    end
    local function label(x,y,str,color,font,width,align)
        local available=if align==1 then 2*math.min(x-left,right-x)
            elseif align==2 then x-left else right-x
        local w=math.min(width,available)*W
        if w<=0 then return end
        local xx=X+x*W
        local clip=xx-(if align==1 then w/2 elseif align==2 then w else 0)
        vise.ui.push_clip_rect(clip,Y+y*H,w,math.min(.995-y,.069)*H)
        text(xx,Y+y*H,fit(str,font,w),color,font,align,w)
        vise.ui.pop_clip_rect()
    end
    local function icon(name,x,y,width,color)
        local d=width*W
        vise.ui.draw_image(DIR.."lucide-"..name..".png",X+x*W-d/2,Y+y*H-d/2,d,d,color[1],color[2],color[3],color[4])
    end
    local function chevron(x,y,rightwards,color)
        icon(if rightwards then "chevron-right" else "chevron-left",x,y,.050,color)
    end
    local function waveform(x,y)
        for i,h in ipairs({.012,.024,.036,.020,.028}) do
            local motion=if animations and st.playing then .84+.16*math.sin(8*clock+i*2) else 1
            box(x+(i-1)*.017,y-h*motion/2,.009,h*motion,ACC,.005*W)
        end
    end
    local style=if service=="yandex" then "yandex" else "spotify"
    local function texture(name,x,y,w,h,opacity)
        return vise.ui.draw_image(DIR.."glass-"..name..".png",X+x*W,Y+y*H,w*W,h*H,1,1,1,opacity or 1)
    end
    local function draw_art()
        local y,size=104/1024,416/512
        if amoled then y,size=.112,.748 elseif classic then y,size=.132,.668 end
        local edge=math.min(W,H/2)*size
        local x=.5-edge/(2*W)
        y+=(H*size/2-edge)/(2*H)
        if classic then
            box(left,.103,content,.391,stereo.edge,.025*W)
            box(left+.004,.105,content-.008,.387,stereo.screen,.021*W)
            -- Twin level strips are decorative and stop moving on pause.
            for side=0,1 do
                local x=if side==0 then .104 else .858
                local peak=if not st.playing then 0 elseif animations then
                    11+math.floor(3*math.sin(5*clock+side)+2*math.cos(13*clock+side)) else 11
                for i=1,16 do
                    box(x,.465-i*.0199,.038,.013,if i>peak then stereo.panel
                        elseif i>13 then stereo.red else ACC,.003*W)
                end
            end
        elseif amoled then
            box(x-.006,y-.003,edge/W+.012,edge/H+.006,neon.panel,.075*W)
        end
        local image=if switching or selecting then nil else st.cover
        local reveal=if animations then smooth((clock-cover_at)/.24) else 1
        if not image or image=="" or not vise.ui.draw_image(image,X+x*W,Y+y*H,edge,edge,1,1,1,.32+.68*reveal) then
            texture("disc-"..style,x,y,edge/W,edge/H)
        end
    end
    local function slider(x,y,w,value,active,fill)
        local v=math.clamp(value,0,1)
        if classic then
            box(x,y,w,.008,stereo.screen,1)
            if v>0 then box(x,y,w*v,.008,ACC,1) end
            box(x+w*v-.012,y-.006,.024,.020,if active then ACC else WHITE,2)
            if active then box(x+w*v-.003,y-.004,.006,.016,INK,0) end
            return
        end
        if amoled and not active then fill=ACC end
        local height=if active then .010 else .006
        box(x,y,w,height,TRACK,4)
        if v>0 then box(x,y,w*v,height,fill,4) end
        dot(x+w*v,y+height/2,(if active then .034 else .019)*W,if active then WHITE else fill)
    end
    local function track_title(x,y,song)
        local w=content*W
        if title_cache.song~=song or title_cache.font~=f.title then
            local t=display_text(song:gsub("[%c]"," "))
            title_cache={song=song,font=f.title,text=t,width=measure(t,f.title)}
        end
        local t=title_cache.text
        local overflow=title_cache.width-w
        local travel=math.max(0,overflow)/(W*.17)
        local age=clock-title_at
        if animations and not switching and overflow>0 and age>.9 and age<1.6+travel then
            local px,py=X+x*W,Y+y*H
            vise.ui.push_clip_rect(px,py,w,.060*H)
            text(px-math.min(overflow,(age-.9)*W*.17),py,t,WHITE,f.title)
            vise.ui.pop_clip_rect()
        else
            if amoled and overflow<=0 then label(.5,y,song,WHITE,f.title,content,1)
            else label(x,y,song,WHITE,f.title,content) end
        end
    end

    if amoled then
        box(0,0,1,1,BLACK,0)
        if view.kind=="player" then
            box(left,.902,content,.068,neon.panel,.034*H)
        end
    elseif classic then
        box(0,0,1,1,stereo.base,0)
        box(0,0,1,.094,stereo.panel,0)
        box(0,.093,1,.002,stereo.edge,0)
        if view.kind=="player" then
            box(.051,.505,.898,.171,stereo.screen,.020*W)
            box(left,.901,content,.070,stereo.screen,.012*W)
            box(left,.814,content,.002,stereo.edge,0)
        end
    else
        texture(if view.kind=="player" then style else "menu-"..style,0,0,1,1)
        if palette then box(0,0,1,1,palette,0) end
    end
    if view.kind=="player" then
        local duo=#services>1
        if selected=="source" then box(left,.024,.606,.063,ACC,32) end
        local head=if selected=="source" then INK else WHITE
        if selected=="source" then
            label(.126,.039,if service=="spotify" then L("To Yandex Music","Яндекс Музыка") else L("To Spotify","На Spotify"),head,f.smallb,.46)
        else
            waveform(.104,.056)
            label(.195,.039,provider(),head,f.smallb,.414)
        end
        if duo then
            chevron(.638,.056,true,head)
            hotspot(left,.024,.606,.063,function()
                select_row({op="chooseService",value=if service=="spotify" then "yandex" else "spotify"})
            end,"source")
        end
        if selected=="settings" then dot(.739,.056,.103*W,ACC) end
        icon("settings",.739,.056,.066,if selected=="settings" then INK else WHITE)
        hotspot(.686,.024,.109,.063,open_settings,"settings")
        local focused=selected=="favorite"
        if focused then dot(.859,.056,.118*W,ACC) end
        local heart=if focused then INK elseif liked then ACC elseif liking then GREY else WHITE
        local d=(if liking and animations then .060+.007*math.sin(clock*10) else .066)*W
        vise.ui.draw_image(DIR..(if liked then "liked.png" else "heart.png"),
            X+.859*W-d/2,Y+.056*H-d/2,d,d,heart[1],heart[2],heart[3],1)
        hotspot(.795,.024,.128,.063,favorite,"favorite")
        draw_art()

        local title=if selecting then L("Switching player…","Смена плеера…")
            elseif switching then L("Changing track…","Смена трека…")
            elseif st.title and #st.title>0 then st.title
            elseif st.routed then L("Syncing…","Синхронизация…")
            else L("No track","Нет трека")
        local artist=if st.state and not st.desktop then L("Open "..provider().." on the PC","Открой "..provider().." на ПК")
            elseif selecting then L("Connecting…","Подключение…")
            elseif not switching and st.artist and #st.artist>0 then st.artist else provider()
        local intro=if animations then (1-smooth((clock-title_at)/.25))*.007 else 0
        track_title(left,.516+intro,title)
        label(if amoled then .5 else left,.565+intro,artist,GREY,f.body,content,if amoled then 1 else 0)

        local pos=position()
        local has_timing=not selecting and not switching and (st.duration or 0)>0
        local ratio=if has_timing then math.clamp(pos/math.max(1,st.duration or 0),0,1) else 0
        slider(left,.623,content,ratio,selected=="seek",if selected=="seek" then ACC else WHITE)
        local time_color=if selected=="seek" then ACC else GREY
        if untilTime<=clock then
        label(left,.639,if has_timing then mmss(pos) else "-:--",time_color,f.small,.22)
        label(right,.639,if has_timing then mmss(st.duration) else "-:--",time_color,f.small,.24,2)
        local status=if selecting then ""
            elseif tune_seq then L("Tuning…","Настройка…")
            elseif (direct_active or st.routed) and (muted or radio_volume==0) then L("Muted","Без звука")
            elseif direct_active then "Windows"
            elseif st.routed then (if st.playing then L("On air","В эфире") else L("Ready","Готово"))
            elseif st.cold and not st.playing and not wake_until then L("Press Play","Нажми Play")
            elseif st.tuned then L("Connecting…","Подключение…")
            elseif st.ready==false then L("Starting…","Запуск…")
            else L("Select radio","Выбери радио")
        if selected=="favorite" then
            status=if liking then L("Adding…","Добавляю…") elseif liked then L("Saved","В избранном")
                else L("Like track","В избранное")
        end
        label(.5,.639,status,ACC,f.small,.465,1)
        else
            label(.5,.639,notice,ACC,f.small,content,1)
        end
        hotspot(left,.606,content,.063,nil,"seek",function(dx)
            if not switching and (st.duration or 0)>0 and (direct_active or st.can_play~=false) then
                -- Repeated steps may arrive before the previous Windows timeline update.
                local value=math.floor(math.clamp(position()+dx*10000,0,st.duration))
                pending_seek={value=value,seq=send("seek",{value=value}),untilTime=clock+1.5}
            end
        end)

        for i,id in ipairs({"shuffle","prev","play","next","repeat"}) do
            local x=.5+(i-3)*.176
            local y=758/1024
            local active=selected==id
            local pulse=if animations and transport_id==id then 1-smooth((clock-transport_at)/.22) else 0
            if classic then
                local on=(id=="shuffle" and st.shuffle==true) or (id=="repeat" and (st.repeatMode or 0)>0)
                local name=if id=="play" then (if st.playing then "pause" else "play")
                    elseif id=="prev" then "skip-back" elseif id=="next" then "skip-forward"
                    elseif id=="repeat" and st.repeatMode==2 then "repeat-1" else id
                local top=.692+pulse*.004
                box(x-.079,.691,.158,.099,stereo.screen,W*.015)
                box(x-.078,top,.156,.090,if active then ACC else stereo.edge,W*.014)
                box(x-.076,top+.003,.152,.087,if active then ACC else stereo.key,W*.012)
                icon(name,x,y+pulse*.004,.076,if active then INK elseif on then ACC else WHITE)
                if on then box(x-.026,.770,.052,.004,if active then INK else ACC,1) end
            elseif id=="play" then
                local d=.176-pulse*.018
                if active then
                    dot(x,y,.205*W,ACC)
                    dot(x,y,.195*W,INK)
                end
                if amoled then dot(x,y,d*W,if active then ACC else WHITE)
                else texture("lens",x-d/2,y-d/4,d,d/2) end
                icon(if st.playing then "pause" else "play",x,y,.084-pulse*.010,INK)
            else
                local mode_on=(id=="shuffle" and st.shuffle==true) or (id=="repeat" and (st.repeatMode or 0)>0)
                local name=if id=="prev" then "skip-back" elseif id=="next" then "skip-forward"
                    elseif id=="repeat" and st.repeatMode==2 then "repeat-1" else id
                if active then dot(x,y,.132*W,ACC) end
                icon(name,x,y,.076-pulse*.012,if active then INK elseif mode_on then ACC else WHITE)
                if mode_on then dot(x,y+.031,.009*W,ACC) end
            end
            local function activate()
                if id=="play" then toggle()
                elseif id=="prev" or id=="next" then switch(id)
                else playback_mode(id) end
            end
            hotspot(x-.085,.689,.170,.103,activate,id)
        end

        do
            local vol=if muted then 0 else radio_volume
            local caption=if volume_kind=="app" then provider()
                elseif volume_kind=="mixer" then L("App mixer","Микшер приложения")
                elseif volume_kind=="waiting" then L("Waiting for player","Ожидание плеера")
                elseif direct_active then L("Player volume","Громкость плеера")
                else L("Game volume","Громкость в игре")
            icon(if vol==0 then "volume-x" else "volume-2",.108,.865,.060,if selected=="volume" then ACC else GREY)
            slider(.16,.880,.755,vol/100,selected=="volume",if selected=="volume" then ACC else WHITE)
            label(.16,.842,caption,if selected=="volume" then ACC else GREY,f.small,.57)
            label(right,.842,if volume_kind=="waiting" then "—" else tostring(vol).."%",WHITE,f.small,.15,2)
            hotspot(left,.833,content,.065,toggle_mute,"volume",function(dx)
                adjust_volume((if muted then 0 else radio_volume)+5*dx)
            end)
        end
        local half=content/2

        local function output_button(x,id,title,is_direct)
            local active=direct_active==is_direct
            local focused=selected==id
            local disabled=is_direct and not direct_allowed
            if focused then box(x+.004,.905,half-.008,.061,WHITE,if classic then 4 else .031*H) end
            local shade=if classic then stereo.dark elseif amoled then neon.panel else theme.tint
            if active or focused then box(x+.010,.909,half-.020,.053,if active then (if focused then shade else ACC) else INK,if classic then 3 else .027*H) end
            local tint=if disabled then GREY elseif active and not focused then INK else WHITE
            label(x+half/2,.919,title,tint,f.smallb,half-.035,1)
            hotspot(x,.901,half,.070,function()
                if not is_direct and not direct_active and not st.routed then
                    request_radio()
                else
                    set_direct(is_direct)
                end
            end,id)
        end
        output_button(left,"radioOutput",L("Radio","Радио"),false)
        output_button(left+half,"directOutput",L("Direct","Напрямую"),true)
    else
        local v=view
        local back_color=if selected=="back" then ACC else WHITE
        chevron(.094,.057,false,back_color)
        label(.128,.045,L("Back","Назад"),back_color,f.small,.30)
        hotspot(left,.023,.29,.066,go_back,"back")
        waveform(.845,.057)
        label(left,.108,v.title,WHITE,f.heading,content)
        if v.rows and #v.rows>7 then label(right,.166,tostring(v.sel).." / "..#v.rows,GREY,f.small,.20,2) end
        if v.hint then label(left,.168,v.hint,GREY,f.small,content) end

        if v.capture then
            local pulse=if animations then .72+.28*math.sin(clock*4) else 1
            local signal={ACC[1],ACC[2],ACC[3],pulse}
            icon("keyboard",.50,.374,.40,signal)
            label(.5,.501,L("Press a key","Нажми клавишу"),WHITE,f.heading,.79,1)
            label(.5,.565,L("A–Z, 0–9 · Esc to cancel","A–Z, 0–9 · Esc — отмена"),GREY,f.small,.82,1)
        else
            local start=list_start(v)
            for i=start,math.min(start+6,#v.rows) do
                local item=v.rows[i]
                local y=.212+(i-start)*.101
                local focused=selected=="list"..i
                local description=if item.op=="services" then provider() elseif item.op=="favorite" then st.title or "" else item.artist or ""
                local marker=if item.op=="animations" or item.op=="directAllowed" or item.op=="follow" or item.op=="autoplay" then "toggle"
                    elseif item.op=="theme" then "theme"
                    elseif item.op=="chooseService" then "service"
                    elseif item.op=="auto" or item.op=="ru" or item.op=="en" then "language" else nil
                local chosen=(marker=="theme" and appearance==item.value) or (marker=="language" and item.op==language_mode) or (marker=="service" and item.value==service)
                if classic then
                    box(left,y,content,.091,if focused then ACC else stereo.edge,W*.010)
                    box(left+.004,y+.002,content-.008,.087,if focused then stereo.dark else stereo.panel,W*.008)
                elseif amoled then
                    if focused then
                        box(left,y,content,.091,neon.panel,W*.025)
                        box(left,y+.018,.007,.055,ACC,W*.004)
                    else
                        box(.12,y+.094,.77,.001,neon.line,0)
                    end
                else
                    box(left,y,content,.091,if focused then ACC else SHINE,W*.047)
                    box(left+.004,y+.002,content-.008,.087,if focused then theme.tint else GLASS,W*.045)
                end
                local tx=.120
                if marker=="service" then
                    dot(.156,y+.045,W*.045,themes[item.value].accent)
                    tx=.208
                end
                label(tx,y+(if description~="" then .011 else .028),item.title,if focused then ACC else WHITE,f.row,if marker then .79-tx else .738)
                if description~="" then label(tx,y+.050,description,GREY,f.small,.68) end
                if marker=="toggle" then
                    local on=if item.op=="animations" then animations elseif item.op=="follow" then follow elseif item.op=="autoplay" then autoplay else direct_allowed
                    box(.782,y+.031,.108,.028,if on then ACC else TRACK,14)
                    dot(if on then .862 else .810,y+.045,W*.042,if on then BLACK else WHITE)
                elseif chosen then
                    icon("check",.847,y+.045,.058,ACC)
                elseif not marker and (item.op=="shortcuts" or item.op=="shortcut" or item.op=="manualBinding" or item.op=="services" or item.op=="playback" or item.op=="library" or item.op=="appearance" or item.op=="language" or item.op=="timer" or item.op=="history") then
                    chevron(.853,y+.045,true,if focused then ACC else GREY)
                end
                hotspot(left,y,content,.091,function() v.sel=i select_row(item) end,"list"..i,nil,i)
            end
        end
    end
end

local glass_sel = -1
local glass_check = 0

local function glass_age(ui, slot): number?
    local _, line=ui.glass_debug(2,slot)
    if type(line)~="string" or not string.find(line," 512x1024 fmt=29 flags=0x1 ",1,true) then
        return nil
    end
    local slots=tonumber(string.match(line,"slots=(%d+)")) or 0
    return if slots>0 then tonumber(string.match(line,"last=([%d%.]+)s")) else nil
end

local function pick_glass(): boolean
    local ui = vise.ui
    if clock<glass_check then return glass_sel>=0 end
    -- Keep the selected surface as long as it still has recently used views.
    -- Selecting a different slot rewrites the descriptors in the Glass bridge.
    local selected=ui.glass_debug(3)
    if glass_sel>=0 and selected==glass_sel then
        local age=glass_age(ui,glass_sel)
        if age and age<=1.25 then
            glass_check=clock+.55
            return true
        end
    end
    local best, best_last = -1, math.huge
    local n = ui.glass_debug(0)
    for i = 0, n - 1 do
        local age=glass_age(ui,i)
        if age and (age<best_last or (age==best_last and i==selected)) then
            best,best_last=i,age
        end
    end
    if best>=0 and best~=selected and ui.glass_debug(1,best)~=best then best=-1 end
    glass_sel = best
    glass_check=clock+(if best>=0 then .55 else .15)
    return best >= 0
end

-- The home screen's own arrows/buttons are off while the app is shown.
local inputs_off = false
local inputs_logged = false
local function home_inputs(on: boolean)
    if inputs_off == not on then
        return
    end
    local gameui = vise.gameui
    if type(gameui) == "table" and type(gameui.phone) == "table" and type(gameui.phone.set_inputs) == "function" then
        local ok, why = gameui.phone.set_inputs(on)
        if not ok and not inputs_logged then
            inputs_logged = true
                    end
        if ok or on then
            inputs_off = not on
        end
    end
end

local tile=nil
local native_tile=false
local suppress=0
local was_open=false
local claimed=false
local function claim(on)
    if on==claimed then return end
    local phone=vise.gameui and vise.gameui.phone
    if tile and phone and phone.overlay_set then
        phone.overlay_set(tile,on,"Carbon VI")
    end
    claimed=on
end
local ready=0
local glass_at=nil
local opened_at=0
local input_ping=0
local input_active=false
local function sync_input(active)
    if active~=input_active or (active and clock>=input_ping) then
        vise.events.emit("carbon:cmd",{inputActive=active})
        input_active=active
        input_ping=clock+.25
    end
end
if stock_screen then
    vise.log("Carbon VI: using VISE screen_rect, F8 toggles the player")
elseif not glass_supported then
    vise.log("Carbon VI: phone drawing API unavailable")
end
local last_error=nil
local warned=false
vise.log("Carbon VI: phone script started")
local block=0
local function openApp(source, is_native_page)
    if visible or not (glass_supported or stock_screen) then return end
    standalone=source=="F8" or source=="panel shortcut"
    native_page=is_native_page
    local phone=vise.gameui.phone
    page_focus=if native_page and phone.focus_seq then phone.focus_seq() else nil
    visible=true
    if not native_page and phone.is_open and phone.is_open() then
        claim(true)
        home_inputs(false)
    end
    opened_at=clock
    key_sources={}
    glass_at=nil
    glass_check=0
    glass_sel=-1
    keys_native={active=false,held=0,edges={}}
    repeat_at={}
    targets={}
    target_view=view
    vise.log("Carbon VI: player opened via "..source)
    reset()
    if clock-last_track_at>3 then
        st={}
        clear_favorite()
    end
    suppress=clock+.2
    send("hello")
    poll=0
end
local GAME_BACK={0x308588E6,0x22A3B800,0x156F7119}
local function block_native_back()
    local n=vise.native
    if n and n.available and n.available() then
        for _,action in ipairs(GAME_BACK) do
            pcall(n.call,"PAD::DISABLE_CONTROL_ACTION","i32,u32,b->",0,action,false)
        end
    end
end
local function gameKeys(n)
    if block~=n and vise.input.block_game_keys then vise.input.block_game_keys(n) block=n end
end
closeApp=function()
    end_capture()
    pending_seek=nil
    visible=false
    standalone=false
    sync_input(false)
    if service~="" then send_bindings() end
    claim(false)
    gameKeys(0)
    home_inputs(true)
    keys_native={active=false,held=0,edges={}}
    pad.edges={}
    targets={}
    target_view=nil
end
local open_until=nil
local shortcut_sources={}
local function run_shortcut(action,source)
    if service=="" or visible or selecting then return end
    if not bindings[action] or bindings[action]==0 then return end
    if action==8 and not direct_allowed then return end
    -- Native events can arrive one frame before or after the VISE keyboard edge.
    local previous=shortcut_sources[action]
    if previous and previous.source~=source and clock-previous.at<.15 then
        shortcut_sources[action]=nil
        return
    end
    shortcut_sources[action]={source=source,at=clock}
    if action==2 and stock_screen and not tile then
        openApp("panel shortcut",false)
    elseif action==2 and tile then
        open_until=clock+2.4
        local phone=vise.gameui and vise.gameui.phone
        if phone and phone.is_open and not phone.is_open() then send("open_phone") end
    elseif action==3 then
        request_radio()
    elseif action==4 then
        -- State polling is paused while the phone is closed. Let Windows toggle the live session.
        send("toggle")
    elseif action==5 then
        switch("prev")
    elseif action==6 then
        switch("next")
    elseif action==7 then
        toggle_mute()
    elseif action==8 then
        set_direct(not direct_active)
    end
end
vise.events.on("carbon:shortcut",function(p)
    if type(p)~="table" or not p.action then return end
    if p.key and p.key~=bindings[p.action] then return end
    run_shortcut(p.action,"native")
end)
local function register_phone(g)
    -- Avoid calling picture_load when the host already reported no phone.
    -- In Classic this can disable pictures for the entire session.
    if stock_screen and type(g.status)=="function" then
        local ok,status=pcall(g.status)
        if ok and type(status)=="string" and string.find(status,"phone=unavailable",1,true) then
            if not phone_unavailable then
                vise.log("Carbon VI: phone unavailable, using F8 panel without registering a picture")
            end
            phone_unavailable=true
            return
        end
    end
    phone_unavailable=false
    local opts={id="carbon_vi",label="Carbon VI",icon_path=DIR.."icon.png"}
    opts.on_open=function()openApp("tile",opts.stock_id~=nil)end
    local why
    tile,why=GameUI.phone.app(opts)
    if not tile and stock_screen and why=="not_supported" and type(g.phone.selected_app)=="function" then
        opts.on_open=nil
        tile,why=GameUI.phone.app(opts)
    end
    if not tile and glass_supported and g.phone and g.phone.focus_seq and vise.input.block_game_keys then
        opts.stock_id=0x5E18DE2B
        tile,why=GameUI.phone.app(opts)
    end
    native_tile=opts.stock_id~=nil and tile~=nil
    if tile then
        vise.log("Carbon VI: phone app registered, id="..tostring(tile))
    elseif last_error~=tostring(why) then
        last_error=tostring(why)
        vise.log("Carbon VI: phone app registration failed: "..last_error)
    end
end
vise.on_tick(function(dt)
    clock+=dt
    if liking and clock>=liking.untilTime then
        liking=nil
        favorite_message(L("Check the player","Проверь плеер"))
    end
    if sleep_at and clock>=sleep_at and not selecting then
        sleep_at=nil
        send("pause")
        say(L("Sleep timer","Таймер сна"))
    end
    if follow and #services>1 and clock>=detect_at and not selecting and not tune_seq and not output_seq and view.kind=="player" then
        send("detect")
        detect_at=clock+3
    end
    if selecting and clock>=selecting then
        selecting=nil
        say(L("Check the desktop player","Проверь плеер на ПК"))
        send("hello")
    end
    if wake_until and clock>=wake_until then
        wake_until=nil
        if not direct_active and not st.routed then
            say(L("Start the track on your PC","Запусти трек на ПК"))
        end
    end
    if pending_seek and clock>=pending_seek.untilTime then pending_seek=nil end
    GameUI.update()
    if not visible and service~="" and not open_until then
        for action=2,8 do
            local key=bindings[action]
            if key~=0 and vise.input.just_pressed(key) then
                run_shortcut(action,"vise")
            end
        end
    end
    if tune_seq and clock>=tune_deadline then
        cancel_tuning=tune_pending~=nil
        tune_seq,tune_pending=nil,nil
        say(L("Select Carbon VI on the radio","Выбери Carbon VI в радио"))
    end
    if cancel_tuning then
        send("station_step",{phase=2})
        cancel_tuning=false
    end
    if tune_pending and clock>=tune_pending.next then
        tune_pending.step=send("station_step",{phase=tune_pending.phase})
        tune_pending.phase=0
        tune_pending.next=clock+.10
    end
    if view.capture and clock>view.capture.untilTime then
        end_capture()
        view.hint=L("Try again or choose from the list","Повтори или выбери из списка")
    end
    local g=vise.gameui
    if #services==0 and clock>=ready then
        send("hello")
        ready=clock+1.5
        if clock>15 and not warned then
            warned=true
            vise.log("Carbon VI: waiting for enabled providers from carbon_vi.asi")
        end
    end
    local phone_open=g and g.phone and g.phone.is_open and g.phone.is_open()
    if (glass_supported or stock_screen) and #services>0 and not tile and (clock>=ready or (phone_open and not was_open)) and g and g.available() then
        ready=clock+(if phone_open then 1 else 5)
        register_phone(g)
    end
    if stock_screen and vise.input.just_pressed("F8") and service~="" then
        open_until=nil
        if visible then closeApp() else openApp("F8",false) end
    end
    if open_until then
        if visible or clock>open_until then
            open_until=nil
        elseif phone_open and tile then
            open_until=nil
            -- The stock clone can be opened from its icon. With the phone home already
            -- visible, the same glass app can claim the phone and release it on Back.
            openApp("shortcut",false)
        end
    end
    if not visible and tile and not native_tile and phone_open and g.phone.selected_app and
        (vise.input.just_pressed(16) or confirm_pressed()) then
        local selected=g.phone.selected_app()
        if type(selected)=="table" and selected.id==tile then openApp("focused icon",false) end
    end
    if g and g.phone and g.phone.is_open then
        local showing=phone_open
        if visible and not showing and (was_open or (stock_screen and not standalone and clock-opened_at>.4)) and not native_page then closeApp() end
        was_open=showing
    end
    if visible and native_page and page_focus~=nil and clock>suppress and g.phone.focus_seq()~=page_focus then
        if phone_open and #stack>0 and back_pressed() then
            native_page=false
            claim(true)
            home_inputs(false)
        else closeApp() end
    end
    if visible and native_page and #stack>0 then block_native_back() end
    if visible and clock-(glass_at or opened_at)>(if stock_screen and not glass_at then 6 else 1.5) then
        vise.log("Carbon VI: phone texture was not available, closing player")
        closeApp()
    end
    if stock_screen and visible and was_open and tile and clock>=input_ping then
        -- VISE automatically releases occupancy on a home grid refresh.
        if claimed and g.phone.screen_state then
            local state=g.phone.screen_state()
            if type(state)=="table" and state.overlay_token==0 then claimed=false end
        end
    end
    claim(visible and was_open and not native_page)
    home_inputs(not (visible and was_open and not native_page))
    -- Sample the native slider between metadata polls, including while paused.
    -- With the phone closed only a configured mute binding needs fresh readings.
    if service~="" and not selecting and clock>=next_volume then
        if visible and not view.capture and volume_kind=="app" and poll>dt then
            send("volume_read")
            next_volume=clock+.30
        elseif not visible and bindings[7]~=0 then
            send("volume_read")
            next_volume=clock+2
        end
    end
    if visible then
        if clock>suppress then input() end
    end
    if visible then
        pad.edges={}
        keys_native.edges={}
        if switching and clock>switching.untilTime then switching=nil end
        poll-=dt
        if poll<=0 and not view.capture and not selecting then
            if service=="" then send("hello") else send("state") end
            next_volume=clock+.30
            poll=if switching or wake_until then .22 elseif view.kind~="player" then 1.8 elseif st.desktop==false then 1.5 elseif st.playing==false and st.cover and st.cover~="" then .90 else .55
        end
    end
    sync_input(visible and glass_at~=nil and clock-glass_at<.45)
    gameKeys(if not visible then 0 elseif view.capture then 2 else 1)
end)
local function screen_bounds()
    local vw,vh=vise.ui.viewport_size()
    if not vw or not vh or vw<=0 or vh<=0 then return end
    local x,y,w,h
    if was_open and not standalone then x,y,w,h=phone_api.screen_rect() end
    if type(x)~="number" or type(y)~="number" or type(w)~="number" or type(h)~="number"
        or not (x>=0 and y>=0 and w>.04 and h>.1 and x+w<=1.001 and y+h<=1.001) then
        if not standalone then
            x,y,w,h=.775,.445,.175,.485
        else
            local height=math.min(vh*.78,vw*1.6)
            return math.floor(.95*vw-height/2),math.floor((vh-height)/2),math.floor(height/2),math.floor(height)
        end
    end
    return math.floor(x*vw+.5),math.floor(y*vh+.5),math.floor(w*vw+.5),math.floor(h*vh+.5)
end
vise.ui.on_hud(function()
    if not visible then return end
    if not (was_open or native_page or standalone) then return end
    local x,y,w,h=0,0,nil,nil
    if stock_screen then
        x,y,w,h=screen_bounds()
        if not w or not h then return end
    else
        if not pick_glass() then return end
        w,h=vise.ui.glass_begin()
        if not w or not h then
            glass_sel=-1
            glass_check=math.min(glass_check,clock+.15)
            return
        end
    end
    targets={}
    collecting=true
    local ok,err=pcall(function()
        vise.ui.push_clip_rect(x,y,w,h)
        rect(x,y,w,h,BG,0)
        display(x,y,w,h)
        vise.ui.pop_clip_rect()
    end)
    collecting=false
    target_view=view
    if glass_supported then vise.ui.glass_end() end
    if ok then
        if not glass_at then
            vise.log(if stock_screen then "Carbon VI: frame drawn via VISE screen_rect" else "Carbon VI: frame drawn to the phone texture")
        end
        glass_at=clock
    else
        vise.log("Carbon VI: drawing player failed: "..tostring(err))
        closeApp()
    end
end)
vise.on_unload(function()
    closeApp()
    if output_bound then
        send("bindings",{keys={}})
        if tune_pending or cancel_tuning then send("station_step",{phase=2}) end
        if direct_active then send("direct_output",{value=false,unload=true}) end
    end
    if tile then GameUI.phone.remove("app",tile) end
end)
