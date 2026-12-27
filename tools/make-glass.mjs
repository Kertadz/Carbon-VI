// Bake static glass and a fallback disc for Phone Glass. No runtime blur passes.
import { deflateSync, crc32 } from 'node:zlib'
import { writeFileSync } from 'node:fs'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
const out=process.argv[2] || fileURLToPath(new URL('../scripts/carbon_vi/', import.meta.url))
const preview=!!process.argv[2]
const {sin,cos,hypot,exp,abs,max,min,pow,atan2}=Math
const clip=t=>max(0,min(1,t))
const mix=(a,b,t)=>a.map((v,i)=>v+(b[i]-v)*clip(t))
const add=(a,b,t)=>a.map((v,i)=>v+b[i]*t)
const white=[249,254,255]
const bell=t=>exp(-t*t)
const word=n=>{const b=Buffer.alloc(4);b.writeUInt32BE(n);return b}
function chunk(tag,data){
  const block=Buffer.concat([Buffer.from(tag),data])
  return Buffer.concat([word(data.length),block,word(crc32(block))])
}
function draw(name,w,h,paint){
  const data=Buffer.alloc(h*(1+w*4))
  for(let y=0;y<h;y++)for(let x=0;x<w;x++){
    const c=paint(x+.5,y+.5), p=y*(1+4*w)+1+4*x
    const noise=((x*29+y*37+(x*y)%17)%64)/64
    for(let i=0;i<3;i++){
      const s=clip(c[i]/255)
      const lin=s<.04045?s/12.92:pow((s+.055)/1.055,2.4)
      data[p+i]=Math.floor((preview?s:lin)*255+noise)
    }
    data[p+3]=Math.round(255*clip(c[3]??1))
  }
  writeFileSync(join(out,'glass-'+name+'.png'),Buffer.concat([
    Buffer.from('89504e470d0a1a0a','hex'),
    chunk('IHDR',Buffer.concat([word(w),word(h),Buffer.from([8,6,0,0,0])])),
    chunk('IDAT',deflateSync(data,{level:9})),chunk('IEND',Buffer.alloc(0))
  ]))
}
function sdf(x,y,w,h,r){
  const dx=abs(x)-w/2+r,dy=abs(y)-h/2+r
  return min(0,max(dx,dy))+hypot(max(0,dx),max(0,dy))-r
}
for(const warm of [false,true]){
  const id=warm?'yandex':'spotify'
  const ice=warm?[255,163,66]:[44,249,206]
  const flash=warm?[255,75,124]:[41,110,255]
  const sky=warm?[93,53,172]:[80,70,218]
  function field(x,y){
    const u=x/512, v=y/1024
    let c=[15,18,37]
    c=add(c,ice,.61*bell(hypot((u+.05)*1.75,(v-.11)*3.3)))
    c=add(c,sky,.83*bell(hypot((u-.92)*1.9,(v-.22)*3.7)))
    c=add(c,flash,.62*bell(hypot((u-1.11)*2.5,(v-.44)*4.7)))
    c=add(c,ice,.29*bell(hypot((u-.09)*2,(v-.9)*4.6)))
    c=add(c,sky,.55*bell(hypot((u-.98)*1.84,(v-.94)*3.7)))
    const wave=v-.97+.21*u+.065*sin(5*u+.7)
    c=add(c,flash,.38*bell((wave+.045)/.064)+.26*bell(wave/.012))
    c=add(c,ice,.28*bell((wave-.02)/.07))
    const upper=v-.16-.22*sin(2.8*u-.4)
    c=add(c,ice,.43*bell(upper/.035)+.23*bell((upper-.047)/.009))
    return mix(c,[10,18,40],.53*bell((v-.846)/.08)+.26*bell((v-.61)/.10))
  }
  function panel(x,y,c,cx,cy,w,h,r,cover=false){
    const dx=x-cx,dy=y-cy,d=sdf(dx,dy,w,h,r)
    if(d>45)return c
    const shade=sdf(dx,dy-9,w,h,r)
    c=mix(c,[0,3,14],(cover?.6:.36)*bell(max(0,shade)/18))
    if(d>.5)return c
    const t=-d, k=dy/h+.5
    const lens=bell((t-4)/5)
    let g=field(x-dx*.29*lens,y-dy*.54*lens)
    g=mix(g,[24,29,53],cover?.28:.49)
    g=mix(g,white,.045+.09*pow(1-k,2)+.052*bell((t-4)/5))
    const light=pow(abs(.62*dx/w+1.3*dy/h),2)
    g=mix(g,white,(.24+.84*light)*bell((t-1)/.94)+.16*light*bell((t-4)/4))
    return mix(c,g,.5-d)
  }
  draw(id,512,1024,(x,y)=>{
    let c=field(x,y)
    c=panel(x,y,c,195,57,310,64,32)
    c=panel(x,y,c,440,57,64,64,32)
    c=panel(x,y,c,256,312,408,408,40,true)
    c=panel(x,y,c,256,758,456,122,61)
    return panel(x,y,c,256,958,432,72,36)
  })
  draw('menu-'+id,384,768,(x,y)=>mix(field(x*4/3,y*4/3),[9,15,32],.47))
  draw('disc-'+id,392,392,(x,y)=>{
    const u=x/392,v=y/392
    const dx=x-196, dy=y-196, r=hypot(dx,dy), a=atan2(dy,dx)
    let c=mix(ice,sky,.16+.64*u+.23*v)
    const s=v+.31*u+.17*sin(u*4)-.66
    c=mix(c,flash,.6*bell(s/.17)+.25*bell((s-.27)/.10))
    c=add(c,white,.58*bell((s+.19)/.019)+.22*bell((s+.19)/.07))
    c=mix(c,[4,7,23],.63*bell(max(0,hypot(dx-5,dy-14)-168)/16))
    if(r<170){
      const theta=a+.55
      const gloss=pow(abs(cos(theta)),12)+.41*pow(abs(sin(theta)),24)
      const groove=.065*sin(2.9*r)+.031*sin(4*r)+.025*sin(1.2*r)
      c=add([9,11,23],mix(flash,ice,.5+.48*cos(a)),.068+.55*gloss+groove)
      c=add(c,white,.29*pow(gloss,6)+.19*bell((r-163)/1.1)+.14*bell((r-69)/.9))
      for(const gap of [94,119,145])c=mix(c,[6,9,16],.8*bell((r-gap)/1.2))
      if(r<63){
        c=mix(ice,flash,.47+dx/180+dy/230)
        c=mix(c,white,.64*bell((r-58)/1))
        if(r<11)c=r<7?[13,16,30]:white
      }
    }
    return [...c,.5-sdf(dx,dy,392,392,25)]
  })
}
draw('lens',112,112,(x,y)=>{
  const d=hypot(x-56,y-56)
  let c=mix([255,255,255],[188,216,248],y/120+.23*bell((d-48)/5))
  c=mix(c,white,.86*bell((d-54)/1.8)+.4*bell((y-19)/22))
  return [...c,56-d]
})
