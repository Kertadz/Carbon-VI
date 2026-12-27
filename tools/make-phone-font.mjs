// Make a font for the Latin-1 glyph range exposed by VISE Phone Glass.
// Source: Golos Text, SIL OFL 1.1. See licenses/GolosText-OFL.txt.
import { readFileSync, writeFileSync } from 'node:fs';
const [source, target, mode] = process.argv.slice(2);
if (!target) throw new Error('Provide input and output TTF paths');
const font = readFileSync(source);
const names = new Map([
    [1, 'Carbon Phone'], [2, 'Regular'], [3, 'Carbon Phone 1.0'],
    [4, 'Carbon Phone'], [6, 'CarbonPhone'], [16, 'Carbon Phone']
]);
const tables = new Map();
for (let i = 0; i < font.readUInt16BE(4); i++) {
    const row = 12 + i * 16;
    const tag = font.toString('ascii', row, row + 4);
    const offset = font.readUInt32BE(row + 8);
    const length = font.readUInt32BE(row + 12);
    if (tag !== 'DSIG') tables.set(tag, Buffer.from(font.subarray(offset, offset + length)));
}
const cmap = tables.get('cmap');
const subtables = [...Array(cmap.readUInt16BE(2)).keys()].map(i => cmap.readUInt32BE(8 + i * 8));
const format4 = subtables.map(offset => cmap.subarray(offset)).find(t => t.readUInt16BE(0) === 4);
if (!format4) throw new Error('Source must have a Unicode BMP cmap');
const segmentCount = format4.readUInt16BE(6) / 2;
const startBase = 16 + 2 * segmentCount;
const deltaBase = startBase + 2 * segmentCount;
const offsetBase = deltaBase + 2 * segmentCount;
function glyph(cp) {
    for (let i = 0; i < segmentCount; i++) {
        const word = i * 2;
        const lo = format4.readUInt16BE(startBase + word);
        const hi = format4.readUInt16BE(14 + word);
        if (cp < lo || cp > hi) continue;
        const delta = format4.readUInt16BE(deltaBase + word);
        const range = format4.readUInt16BE(offsetBase + word);
        if (!range) return (cp + delta) & 0xffff;
        const id = format4.readUInt16BE(offsetBase + word + range + (cp - lo) * 2);
        return id ? (id + delta) & 0xffff : 0;
    }
    return 0;
}
const glyphs = new Map();
for (let c = 0x20; c <= 0x7e; c++) glyphs.set(c, glyph(c));
for (const [i, c] of [...'АБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯабвгдеёжзийклмнопрстуфхцчшщъыьэюя'].entries()) {
    const oldSlot = 0xa1 + i;
    // U+00AD is a soft hyphen and can be hidden by text renderers.
    const slot = oldSlot === 0xad ? 0xe3 : oldSlot;
    const id = mode === '--from-phone' ? glyph(slot) || glyph(oldSlot) : glyph(c.codePointAt(0));
    if (!id) throw new Error('Missing source glyph: ' + c);
    glyphs.set(slot, id);
}
glyphs.set(0xffff, 0);
const n = glyphs.size;
const power = 2 ** Math.floor(Math.log2(n));
const newMap = Buffer.alloc(12 + 16 + n * 8);
newMap.writeUInt16BE(1, 2);
newMap.writeUInt16BE(3, 4); // Windows
newMap.writeUInt16BE(1, 6); // Unicode BMP
newMap.writeUInt32BE(12, 8);
const sub = newMap.subarray(12);
[4, sub.length, 0, n * 2, power * 2, Math.log2(power), n * 2 - power * 2].forEach((value,i) => sub.writeUInt16BE(value,i*2));
[...glyphs].sort(([a],[b]) => a-b).forEach(([cp,id],i) => {
    const slot = i * 2;
    sub.writeUInt16BE(cp, 14 + slot);
    sub.writeUInt16BE(cp, 16 + n * 2 + slot);
    sub.writeUInt16BE((id - cp) & 0xffff, 16 + n * 4 + slot);
});
tables.set('cmap', newMap);
const nameTable = tables.get('name');
if (nameTable.readUInt16BE(0) !== 0) throw new Error('Name table must use format 0');
const nameCount = nameTable.readUInt16BE(2);
const nameData = nameTable.readUInt16BE(4);
const newNames = Buffer.from(nameTable.subarray(0, 6 + nameCount * 12));
const strings = [];
let strLen = 0;
for (let i = 0; i < nameCount; i++) {
    const row = 6 + i * 12;
    const platform = nameTable.readUInt16BE(row);
    const id = nameTable.readUInt16BE(row + 6);
    const oldLen = nameTable.readUInt16BE(row + 8);
    const offset = nameTable.readUInt16BE(row + 10);
    const replacement = names.get(id);
    const data = replacement
        ? (platform === 0 || platform === 3 ? Buffer.from(replacement, 'utf16le').swap16() : Buffer.from(replacement))
        : nameTable.subarray(nameData + offset, nameData + offset + oldLen);
    newNames.writeUInt16BE(data.length, row + 8);
    newNames.writeUInt16BE(strLen, row + 10);
    strings.push(data);
    strLen += data.length;
}
newNames.writeUInt16BE(newNames.length, 4);
tables.set('name', Buffer.concat([newNames, ...strings]));
tables.get('head').writeUInt32BE(0, 8);
const pad4 = n => (n + 3) & ~3;
function sum(bytes) {
    let v = 0;
    for (let i = 0; i < bytes.length; i += 4) v = (v + bytes.readUInt32BE(i)) >>> 0;
    return v;
}
const directory = [...tables].sort(([a],[b]) => a < b ? -1 : a > b ? 1 : 0);
let fileOffset = 12 + directory.length * 16;
const out = Buffer.alloc(fileOffset + directory.reduce((s,[,b]) => s + pad4(b.length), 0));
const p = 2 ** Math.floor(Math.log2(directory.length));
font.copy(out,0,0,4);
[directory.length,p*16,Math.log2(p),directory.length*16-p*16].forEach((v,i)=>out.writeUInt16BE(v,4+2*i));
let head;
for (const [i,[tag,data]] of directory.entries()){
    const row = 12 + i*16;
    data.copy(out,fileOffset);
    out.write(tag,row,4,'ascii');
    out.writeUInt32BE(sum(out.subarray(fileOffset,fileOffset+pad4(data.length))),row+4);
    out.writeUInt32BE(fileOffset,row+8);
    out.writeUInt32BE(data.length,row+12);
    if (tag === 'head') head = fileOffset;
    fileOffset += pad4(data.length);
}
out.writeUInt32BE((0xb1b0afba - sum(out)) >>> 0,head+8);
writeFileSync(target,out);
console.log('Mapped', glyphs.size-96, 'Cyrillic characters into VISE Latin-1.');
