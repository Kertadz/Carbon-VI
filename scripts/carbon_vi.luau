-- Carbon VI. VISE phone glue and drawing helpers adapted from LimPack (MIT).
local GameUI = require("game_ui")
local DIR = "carbon_vi/"
local visible, clock, poll = false,0,0
-- Phone Glass samples the overlay target as linear color in the phone
-- material. Convert sRGB design colors before submitting them to VISE.
local function linear(channel)
    local value=channel/255
    return if value<=.04045 then value/12.92 else ((value+.055)/1.055)^2.4
end
local function color(r,g,b)
    return {linear(r),linear(g),linear(b),1}
end
local WHITE=color(255,255,255)
local BLACK=color(0,0,0)
local BG=color(18,32,49)
local SURFACE=color(32,32,32)
local GREY=color(179,179,179)
local ACC=color(29,185,84)
local TRACK=color(64,64,64)
local DIVIDER=color(43,43,43)
local animations=not (vise.storage and vise.storage.get("animations")=="off")
local st, services, service, at = {},{},"",0
local last_track_at=-10
local switching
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
local tune_seq,tune_pending=nil,nil
local cancel_tuning=false
local function L(en,ru)
    return if language=="ru" then ru else en
end
local function provider()
    return "Spotify"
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
    ["Включите Carbon VI в VODKA"]="Enable Carbon VI in VODKA",
    ["Радио ещё не готово"]="Radio is starting",
    ["Ожидание звука радио"]="Waiting for radio audio",
    ["Выберите Carbon VI в колесе радио"]="Select Carbon VI in the radio wheel",
    ["Обновите Carbon VI в VODKA"]="Update Carbon VI in VODKA",
    ["Запустите плеер на ПК"]="Open Spotify on the PC",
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
local function send_volume()
    send("volume",{value=if muted then 0 else radio_volume})
end
local function adjust_volume(value)
    if radio_volume>0 then previous_volume=radio_volume end
    radio_volume=math.clamp(value,0,100)
    muted=false
    if vise.storage then
        vise.storage.set("volume",tostring(radio_volume))
        vise.storage.set("radioMuted","off")
    end
    send_volume()
end
local function toggle_mute()
    if radio_volume==0 then adjust_volume(previous_volume) return end
    muted=not muted
    if vise.storage then vise.storage.set("radioMuted",if muted then "on" else "off") end
    send_volume()
end
local function send_bindings()
    local keys=table.clone(bindings)
    if not direct_allowed then keys[8]=0 end
    send("bindings",{keys=keys})
end
local function set_direct(active)
    if active and not direct_allowed then
        say(L("Allow Direct in audio settings","Разреши «Напрямую» в настройках звука"))
        return
    end
    if active==direct_active then return end
    cancel_tuning=tune_pending~=nil
    tune_seq,tune_pending=nil,nil
    direct_active=active
    output_seq=send("direct_output",{value=active})
    poll=0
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
    return math.max(1,math.min(v.sel-2,#v.rows-5))
end
local function toggle()
    transport_id,transport_at="play",clock
    send(if not direct_active and st.can_play==false and st.playing then "pause" else "toggle")
    poll=.13
end
local function same_track(a,b)
    if a.id and a.id~="" and b.id and b.id~="" then return a.id==b.id end
    return a.title==b.title and (not a.artist or not b.artist or a.artist==b.artist)
end
local function switch(cmd)
    transport_id,transport_at=cmd,clock
    switching={seq=send(cmd),old=st,progress=st.progress or 0,untilTime=clock+3.3}
    poll=.10
end
local function playback_mode(cmd)
    transport_id,transport_at=cmd,clock
    send(cmd)
    poll=.12
end
vise.events.on("carbon:reply",function(p)
    if p.services then
        services=p.services
        if p.language=="ru" or p.language=="en" then
            system_language=p.language
            if language_mode=="auto" then language=system_language end
        end
        if p.selected and table.find(services,p.selected) then service=p.selected
        elseif not table.find(services,service) then service=services[1] or "" end
        if service~="" then
            if not output_bound then
                send_bindings()
                send_volume()
                output_bound=true
            end
        end
        poll=0
        return
    end
    if p.service~=service then return end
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
            poll=0
        end
        return
    end
    if p.outputDirect~=nil then
        if p.seq==output_seq then
            direct_active=p.outputDirect
            if p.msg then say(p.msg) end
        end
        return
    end
    if p.state then
        local known=p.title and #p.title>0
        if not known and not switching and st.title and #st.title>0 and clock-last_track_at<2 then
            p.title,p.artist,p.cover=st.title,st.artist,st.cover
            p.playing=if p.routed then true else st.playing
            p.duration,p.progress=st.duration,st.progress
            if p.playing and (p.duration or 0)>0 then
                p.progress=math.min(p.duration,(p.progress or 0)+(clock-at)*1000)
            end
        elseif known then
            last_track_at=clock
            if not same_track(st,p) then title_at=clock end
        end
        if p.cover and p.cover~="" and p.cover~=st.cover then cover_at=clock end
        local progress=p.progress or 0
        if p.timing==false then p.progress,p.duration=0,0 end
        if switching and known and (not same_track(switching.old,p) or (switching.progress>1500 and progress+1200<switching.progress)) then
            switching=nil
        end
        st,at=p,clock
        return
    end
    if switching and p.seq==switching.seq and p.ok==false then switching=nil end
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
    if switching or (st.duration or 0)<=0 then return 0 end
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
        {title=L("System language","Язык системы"),artist=if language_mode=="auto" then L("Active","Выбран") else "",op="auto"},
        {title="English",artist=if language_mode=="en" then "Active" else "",op="en"},
        {title="Русский",artist=if language_mode=="ru" then "Выбран" else "",op="ru"},
        {title=L("Shortcuts","Горячие клавиши"),op="shortcuts"},
        {title=L("Animations","Анимации"),artist=if animations then L("On","Включены") else L("Off","Выключены"),op="animations"},
        {title=L("Allow Direct","Разрешить прямой режим"),op="directAllowed"},
    }
    list(L("Settings","Настройки"),rows)
end
local function select_row(item)
    if not item then return end
    if item.op=="animations" then
        animations=not animations
        if vise.storage then vise.storage.set("animations",if animations then "on" else "off") end
        item.artist=if animations then L("On","Включены") else L("Off","Выключены")
        return
    end
    if item.op=="shortcuts" then open_shortcuts() return end
    if item.op=="directAllowed" then
        direct_allowed=not direct_allowed
        if not direct_allowed then set_direct(false) end
        if vise.storage then vise.storage.set("directMode",if direct_allowed then "on" else "off") end
        send_bindings()
        return
    end
    if item.op=="shortcut" then binding_options(item) return end
    if item.op=="capture" then start_capture(item) return end
    if item.op=="manualBinding" then binding_choices(item) return end
    if item.op=="bind" then set_shortcut(item) return end
    if item.op=="en" or item.op=="ru" or item.op=="auto" then
        change_language(item.op)
        back()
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
        if vise.input.just_pressed("ESCAPE") then end_capture() end
        return
    end
    if back_pressed() then go_back() return end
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
    display_glyphs[char]=string.char(0xC0+math.floor(slot/64),0x80+slot%64)
end
local function display_text(value)
    -- Only remap rendered text for the VISE font atlas.
    return (value:gsub("[\208\209][\128-\191]",display_glyphs)
        :gsub("…","..."):gsub("·","."):gsub("•","."):gsub("—","-"):gsub("–","-"))
end

local function fonts_for(H: number)
    local ok = F.title ~= nil and F.heading ~= nil and F.body ~= nil and F.row ~= nil and F.small ~= nil and F.smallb ~= nil
    if H == fonts_h and (ok or clock < fonts_retry) then
        return F
    end
    local function load(scale: number, bold: boolean?): number?
        local size=math.floor(H*scale)
        if bold then
            local font=vise.ui.load_font(DIR.."carbon-phone-bold.ttf",size)
            if font then return font end
        end
        return vise.ui.load_font(DIR.."carbon-phone.ttf",size)
    end
    F = {
        title = load(0.042,true),
        heading = load(0.039,true),
        body = load(0.030),
        row = load(0.029),
        small = load(0.022),
        smallb = load(0.023,true),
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

-- align: 0 left, 1 centre, 2 right
local function text(x: number, y: number, s: string, c: { number }, f: number?, align: number?, maxw: number?)
    if align == 1 or align == 2 then
        local w = vise.ui.measure_text(s, f)
        if maxw then w=math.min(w,maxw) end
        x -= if align == 1 then w / 2 else w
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
    if vise.ui.measure_text(t, f) > room then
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
            if vise.ui.measure_text(cand, f) <= room then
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

local function display(X,Y,W,H)
    local f=fonts_for(H)
    local selected=focus_id()
    if transition_view~=view then
        transition_direction=if #stack<transition_depth then -1 else 1
        transition_view,transition_at,transition_depth=view,clock,#stack
    end
    local arrival=if animations then 1-smooth((clock-transition_at)/.20) else 0
    X+=transition_direction*arrival*W*.035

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
        vise.ui.push_clip_rect(clip,Y+y*H,clip+w,Y+math.min(.995,y+.069)*H)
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
    local function gear(x,y,active)
        icon("settings",x,y,.074,if active then ACC else WHITE)
        if active then box(x-.022,y+.025,.044,.002,ACC,1) end
    end
    local function draw_art(y)
        local size=math.min(content,.438*H/W)
        local x=(1-size)*.5
        local image=if switching then nil else st.cover
        local px,py=X+x*W,Y+y*H
        local reveal=if animations then smooth((clock-cover_at)/.34) else 1
        if not image or image=="" or not vise.ui.draw_image(image,px,py,size*W,size*W,1,1,1,.20+.80*reveal) then
            box(x,y,size,size*W/H,SURFACE,8)
            local d=size*W*.32
            vise.ui.draw_image(DIR.."icon.png",px+(size*W-d)/2,py+(size*W-d)/2,d,d,1,1,1,1)
        end
    end
    local function slider(x,y,w,value,active,fill)
        local v=math.clamp(value,0,1)
        box(x,y,w,.0036,TRACK,2)
        if v>0 then box(x,y,w*v,.0036,fill,2) end
        dot(x+w*v,y+.0018,(if active then .024 else .018)*W,fill)
    end
    local function track_title(x,y,song)
        local w=content*W
        local t=display_text(song:gsub("[%c]"," "))
        local overflow=vise.ui.measure_text(t,f.title)-w
        local travel=math.max(0,overflow)/(W*.17)
        local age=clock-title_at
        if animations and not switching and overflow>0 and age>.9 and age<1.6+travel then
            local px,py=X+x*W,Y+y*H
            vise.ui.push_clip_rect(px,py,px+w,py+.060*H)
            text(px-math.min(overflow,(age-.9)*W*.17),py,t,WHITE,f.title)
            vise.ui.pop_clip_rect()
        else
            label(x,y,song,WHITE,f.title,content)
        end
    end

    if view.kind=="player" then
        label(left,.037,"Carbon VI",WHITE,f.smallb,.56)
        local subtitle=if st.state and not st.desktop then L("Open Spotify on the PC","Открой Spotify на ПК") else "Spotify"
        label(left,.064,subtitle,GREY,f.small,.68)
        gear(.895,.064,selected=="settings")
        hotspot(.827,.026,.113,.067,open_settings,"settings")

        if untilTime>clock then label(left,.102,notice,GREY,f.small,content) end
        draw_art(.135)
        local title=if switching then L("Changing track…","Смена трека…")
            elseif st.title and #st.title>0 then st.title
            elseif st.routed then L("Syncing…","Синхронизация…")
            else L("No track","Нет трека")
        local artist=if not switching and st.artist and #st.artist>0 then st.artist else provider()
        track_title(left,.590,title)
        label(left,.642,artist,GREY,f.body,content)

        local pos=position()
        local has_timing=not switching and (st.duration or 0)>0
        local ratio=math.clamp(pos/math.max(1,st.duration or 0),0,1)
        slider(left,.706,content,ratio,selected=="seek",WHITE)
        local time_color=if selected=="seek" then ACC else GREY
        label(left,.719,if has_timing then mmss(pos) else "-:--",time_color,f.small,.22)
        label(right,.719,if has_timing then mmss(st.duration) else "-:--",time_color,f.small,.24,2)
        hotspot(left,.682,content,.059,nil,"seek",function(dx)
            if not switching and (st.duration or 0)>0 and (direct_active or st.can_play~=false) then
                send("seek",{value=math.floor(math.clamp(position()+dx*10000,0,st.duration))})
            end
        end)

        for i,id in ipairs({"shuffle","prev","play","next","repeat"}) do
            local x=.5+(i-3)*.188
            local y=.800
            local active=selected==id
            local pulse=if animations and transport_id==id then 1-smooth((clock-transport_at)/.22) else 0
            if id=="play" then
                dot(x,y,(.192-pulse*.025)*W,ACC)
                icon(if st.playing then "pause" else "play",x,y,.088-pulse*.010,BLACK)
            else
                local mode_on=(id=="shuffle" and st.shuffle==true) or (id=="repeat" and (st.repeatMode or 0)>0)
                local name=if id=="prev" then "skip-back" elseif id=="next" then "skip-forward"
                    elseif id=="repeat" and st.repeatMode==2 then "repeat-1" else id
                icon(name,x,y,.078-pulse*.012,if active or mode_on then ACC else WHITE)
                if mode_on then dot(x,y+.031,.009*W,ACC) end
            end
            if active then box(x-.019,y+.052,.038,.0025,ACC,1) end
            local function activate()
                if id=="play" then toggle()
                elseif id=="prev" or id=="next" then switch(id)
                else playback_mode(id) end
            end
            hotspot(x-.085,.750,.170,.103,activate,id)
        end

        if not direct_active then
            local vol=if muted then 0 else radio_volume
            icon(if vol==0 then "volume-x" else "volume-2",.104,.901,.051,if selected=="volume" then ACC else GREY)
            slider(.153,.899,.766,vol/100,selected=="volume",if selected=="volume" then ACC else WHITE)
            label(.153,.869,L("Game volume","Громкость в игре"),if selected=="volume" then ACC else GREY,f.small,.57)
            label(right,.869,tostring(vol).."%",GREY,f.small,.126,2)
            hotspot(left,.857,content,.065,toggle_mute,"volume",function(dx) adjust_volume(radio_volume+5*dx) end)
        end
        local half=content/2
        box(left,.932,content,.051,SURFACE,14)
        local function output_button(x,id,title,is_direct)
            local active=direct_active==is_direct
            local focused=selected==id
            local disabled=is_direct and not direct_allowed
            if active then box(x+.004,.934,half-.008,.047,TRACK,12) end
            local tint=if disabled then GREY elseif active then ACC else WHITE
            label(x+half/2,.943,title,tint,f.smallb,half-.04,1)
            if focused then box(x+half/2-.022,.976,.044,.002,WHITE,1) end
            hotspot(x,.929,half,.058,function() set_direct(is_direct) end,id)
        end
        output_button(left,"radioOutput",L("Radio","Радио"),false)
        output_button(left+half,"directOutput",L("Direct","Напрямую"),true)
    else
        local v=view
        local back_color=if selected=="back" then ACC else WHITE
        chevron(.094,.057,false,back_color)
        label(.128,.045,L("Back","Назад"),back_color,f.small,.30)
        hotspot(left,.023,.29,.066,go_back,"back")
        label(left,.108,v.title,WHITE,f.heading,content)
        if v.hint then label(left,.168,v.hint,GREY,f.small,content) end
        box(left,.201,content,.0015,DIVIDER,0)

        if v.capture then
            local pulse=if animations then .72+.28*math.sin(clock*4) else 1
            local signal={ACC[1],ACC[2],ACC[3],pulse}
            icon("keyboard",.50,.374,.40,signal)
            label(.5,.501,L("Press a key","Нажми клавишу"),WHITE,f.heading,.79,1)
            label(.5,.565,L("A–Z, 0–9 · Esc to cancel","A–Z, 0–9 · Esc — отмена"),GREY,f.small,.82,1)
        else
            local start=list_start(v)
            for i=start,math.min(start+5,#v.rows) do
                local item=v.rows[i]
                local y=.212+(i-start)*.101
                local focused=selected=="list"..i
                local description=item.artist or ""
                local marker=if item.op=="animations" or item.op=="directAllowed" then "toggle"
                    elseif item.op=="auto" or item.op=="ru" or item.op=="en" then "language" else nil
                local chosen=marker=="language" and item.op==language_mode
                if focused then box(left,y+.009,.005,.060,ACC,1) end
                label(.102,y+(if description~="" then .008 else .025),item.title,if focused then ACC else WHITE,f.row,if marker then .66 else .77)
                if description~="" then label(.102,y+.049,description,GREY,f.small,.69) end
                if marker=="toggle" then
                    local on=if item.op=="animations" then animations else direct_allowed
                    box(.809,y+.025,.105,.026,if on then ACC else TRACK,14)
                    dot(if on then .886 else .836,y+.038,20,if on then BLACK else WHITE)
                elseif chosen then
                    icon("check",.896,y+.037,.052,ACC)
                elseif not marker and (item.op=="shortcuts" or item.op=="shortcut" or item.op=="manualBinding") then
                    chevron(.901,y+.037,true,if focused then ACC else GREY)
                end
                box(.103,y+.088,.815,.0015,DIVIDER,0)
                hotspot(left,y,content,.085,function() v.sel=i select_row(item) end,"list"..i,nil,i)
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
local glass_supported=type(vise.ui.glass_begin)=="function" and
    type(vise.ui.glass_end)=="function" and type(vise.ui.glass_debug)=="function"
if not glass_supported then vise.log("Carbon VI: phone-glass API not available in this VISE build") end
local last_error=nil
local warned=false
vise.log("Carbon VI: phone script started")
local block=0
local function openApp(source, is_native_page)
    if visible or not glass_supported then return end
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
    visible=false
    sync_input(false)
    claim(false)
    gameKeys(0)
    home_inputs(true)
    keys_native={active=false,held=0,edges={}}
    pad.edges={}
    targets={}
    target_view=nil
end
local open_until=nil
vise.events.on("carbon:shortcut",function(p)
    if service=="" or visible or type(p)~="table" then return end
    local action=p.action
    if not bindings[action] or bindings[action]==0 then return end
    if action==2 and tile then
        open_until=clock+2.4
        local phone=vise.gameui and vise.gameui.phone
        if phone and phone.is_open and not phone.is_open() then send("open_phone") end
    elseif action==3 then
        cancel_tuning=tune_pending~=nil
        tune_pending=nil
        tune_seq=send("tune_radio")
    elseif action==4 then
        -- State polling is paused while the phone is closed. Let Windows toggle the live session.
        send("toggle")
    elseif action==5 then
        switch("prev")
    elseif action==6 then
        switch("next")
    elseif action==7 and not direct_active then
        toggle_mute()
    elseif action==8 then
        set_direct(not direct_active)
    end
end)
vise.on_tick(function(dt)
    clock+=dt
    GameUI.update()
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
    if glass_supported and #services>0 and not tile and (clock>=ready or (phone_open and not was_open)) and g and g.available() then
        ready=clock+(if phone_open then 1 else 5)
        local opts={id="carbon_vi",label="Carbon VI",icon_path=DIR.."icon.png"}
        opts.on_open=function()openApp("tile",opts.stock_id~=nil)end
        local why
        tile,why=GameUI.phone.app(opts)
        if not tile and g.phone and g.phone.focus_seq and vise.input.block_game_keys then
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
        if visible and not showing and was_open and not native_page then closeApp() end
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
    if visible and clock-(glass_at or opened_at)>1.5 then
        vise.log("Carbon VI: phone texture was not available, closing player")
        closeApp()
    end
    claim(visible and was_open and not native_page)
    home_inputs(not (visible and was_open and not native_page))
    if visible then
        if clock>suppress then input() end
    end
    if visible then
        pad.edges={}
        keys_native.edges={}
        if switching and clock>switching.untilTime then switching=nil end
        poll-=dt
        if poll<=0 then
            if service=="" then send("hello") else send("state") end
            poll=if switching then .22 else .60
        end
    end
    sync_input(visible and glass_at~=nil and clock-glass_at<.45)
    gameKeys(if not visible then 0 elseif view.capture then 2 else 1)
end)
vise.ui.on_hud(function()
    if not visible or not (was_open or native_page) or not pick_glass() then return end
    local w,h=vise.ui.glass_begin()
    if not w or not h then
        glass_sel=-1
        glass_check=math.min(glass_check,clock+.15)
        return
    end
    targets={}
    collecting=true
    local ok,err=pcall(function()
        vise.ui.push_clip_rect(0,0,w,h)
        rect(0,0,w,h,BG,0)
        display(0,0,w,h)
        vise.ui.pop_clip_rect()
    end)
    collecting=false
    target_view=view
    vise.ui.glass_end()
    if ok then
        if not glass_at then vise.log("Carbon VI: frame drawn to the phone texture") end
        glass_at=clock
    else
        vise.log("Carbon VI: drawing phone texture failed: "..tostring(err))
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
