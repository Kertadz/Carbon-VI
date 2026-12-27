local function nop() end
local function no() return false end
local text_length=utf8.len
shots={}
local draw={}
local function record(k)
    return function(...)
        local a={k,...}
        for i,v in ipairs(a) do a[i]=tostring(v) end
        table.insert(draw,table.concat(a,"\t"))
        return true
    end
end
function shot(n)
    draw={}
    render()
    assert(#draw>8,"empty frame")
    shots[n]=table.concat(draw,"\n")
end
local key,pad=nil,nil
local key_down=nil
function hold(k) key_down=k end
local helper={update=nop,current_vehicle=function() return test_vehicle end,phone={app=function(o) tile=o return 5 end,remove=nop},screen_pixels=function()return {x=0,y=0,w=512,h=1024} end}
function require(_)return helper end
function press(k,p)
    key,pad=k,p
    tick(.016)
    key,pad=nil,nil
end
history={}
local handlers={}
local preferences={}
function reply(p) handlers["carbon:reply"](p) end
function binding(id,value) handlers["carbon:binding"]({id=id,value=value}) end
function shortcut(action,key) handlers["carbon:shortcut"]({action=action,key=key}) end
function cover_ready(id) handlers["carbon:art"]({id=id,ready=true}) end
function raw_controller(n) handlers["carbon:controller"]({connected=true,buttons=n,analog=true,x=0,y=0}) end
function raw_keys(down,edges) handlers["carbon:keys"]({active=down~=nil,held=down,pressed=edges}) end
vise={
    input={just_pressed=function(k)return k==key end,is_down=function(k)return k==key_down end,pad_just_pressed=function(k)return k==pad end},
    events={on=function(name,f) handlers[name]=f end,emit=function(_,v)
        if v.inputActive~=nil then input_lease=v.inputActive
        elseif v.cmd=="art" or v.cmd=="album_art" then last_art=v
        else last=v table.insert(history,v) end
    end},
    storage={get=function(k)return preferences[k] end,set=function(k,v)preferences[k]=v end},
    on_tick=function(f)
        tick=function(dt)
            for i=1,math.max(1,math.ceil(dt/.25)) do
                f(dt/math.max(1,math.ceil(dt/.25)))
                if render and not skip_render then render() end
            end
        end
    end,on_unload=function(f)unload=f end,log=nop,
    gameui={available=function()return true end,phone={is_open=function()return true end,set_inputs=function()return true end}},
    ui={on_hud=function(f)render=f end,viewport_size=function()return 1920,1080 end,load_font=function(_,n)return n end,
        glass_begin=function()
            if no_texture then return nil end
            glass_frames=(glass_frames or 0)+1
            return 512,1024
        end,
        glass_end=function()glass_closed=(glass_closed or 0)+1 end,
        glass_debug=function(op)
            if op==0 then return 1 end
            if op==2 then return 0,"[0] 512x1024 fmt=29 flags=0x1 slots=1 last=0.01s" end
            return 0
        end,
        draw_rect=record("r"),draw_text=record("t"),draw_image=record("i"),draw_line=record("l"),
        measure_text=function(s,n)
            return (text_length(s)*.54+(if s=="Ж" then .15 else 0))*n
        end,push_clip_rect=nop,pop_clip_rect=nop}
}
