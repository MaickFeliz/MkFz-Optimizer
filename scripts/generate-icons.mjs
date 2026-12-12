// Generates clean geometric PNG (32x32, 128x128) and ICO icons for Tauri v2 using Node built-in zlib.
import fs from "node:fs";
import path from "node:path";
import zlib from "node:zlib";

function crc32(buf) {
  let c = 0xffffffff;
  for (let i = 0; i < buf.length; i++) {
    c ^= buf[i];
    for (let k = 0; k < 8; k++) {
      c = (c >>> 1) ^ (0xedb88320 & -(c & 1));
    }
  }
  return (c ^ 0xffffffff) >>> 0;
}

function pngChunk(type, data) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(data.length, 0);
  const t = Buffer.from(type, "ascii");
  const crc = Buffer.alloc(4);
  crc.writeUInt32BE(crc32(Buffer.concat([t, data])), 0);
  return Buffer.concat([len, t, data, crc]);
}

function makeIconPng(size) {
  const raw = Buffer.alloc(size * (size * 4 + 1));
  const rCorner = size * 0.22;

  for (let y = 0; y < size; y++) {
    const rowStart = y * (size * 4 + 1);
    raw[rowStart] = 0; // filter none
    for (let x = 0; x < size; x++) {
      const idx = rowStart + 1 + x * 4;
      // Rounded square mask
      const cx = Math.min(x, size - 1 - x);
      const cy = Math.min(y, size - 1 - y);
      let alpha = 255;
      if (cx < rCorner && cy < rCorner) {
        const dx = rCorner - cx;
        const dy = rCorner - cy;
        if (dx * dx + dy * dy > rCorner * rCorner) {
          alpha = 0;
        }
      }

      // Gradient emerald -> cyan background
      const t = (x + y) / (2 * size);
      let r = Math.round(10 + t * 8);
      let g = Math.round(18 + t * 24);
      let b = Math.round(28 + t * 30);

      // Glowing border
      const edgeDist = Math.min(x, y, size - 1 - x, size - 1 - y);
      if (edgeDist >= 1 && edgeDist <= Math.max(2, size * 0.06)) {
        r = Math.round(0 + t * 56);
        g = Math.round(229 - t * 40);
        b = Math.round(160 + t * 88);
      }

      // Stylized lightning bolt in the center
      const nx = x / size;
      const ny = y / size;
      const inUpperBolt = ny >= 0.22 && ny <= 0.54 && nx >= 0.48 - (ny - 0.22) * 0.65 && nx <= 0.66 - (ny - 0.22) * 0.45;
      const inLowerBolt = ny >= 0.46 && ny <= 0.78 && nx >= 0.52 - (ny - 0.46) * 0.55 && nx <= 0.70 - (ny - 0.46) * 0.75;
      if (inUpperBolt || inLowerBolt) {
        r = Math.round(0 + t * 56);
        g = Math.round(235 - t * 25);
        b = Math.round(165 + t * 80);
      }

      raw[idx] = r;
      raw[idx + 1] = g;
      raw[idx + 2] = b;
      raw[idx + 3] = alpha;
    }
  }

  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(size, 0);
  ihdr.writeUInt32BE(size, 4);
  ihdr[8] = 8; // bit depth
  ihdr[9] = 6; // RGBA
  ihdr[10] = 0;
  ihdr[11] = 0;
  ihdr[12] = 0;

  const sig = Buffer.from([137, 80, 78, 71, 13, 10, 26, 10]);
  const idat = zlib.deflateSync(raw);
  return Buffer.concat([
    sig,
    pngChunk("IHDR", ihdr),
    pngChunk("IDAT", idat),
    pngChunk("IEND", Buffer.alloc(0)),
  ]);
}

function makeIcoFromPng(pngBuf, size) {
  const header = Buffer.alloc(6);
  header.writeUInt16LE(0, 0);
  header.writeUInt16LE(1, 2); // ICO
  header.writeUInt16LE(1, 4); // 1 image

  const entry = Buffer.alloc(16);
  entry[0] = size >= 256 ? 0 : size;
  entry[1] = size >= 256 ? 0 : size;
  entry[2] = 0;
  entry[3] = 0;
  entry.writeUInt16LE(1, 4);
  entry.writeUInt16LE(32, 6);
  entry.writeUInt32LE(pngBuf.length, 8);
  entry.writeUInt32LE(22, 12);

  return Buffer.concat([header, entry, pngBuf]);
}

const outDir = path.resolve("src-tauri", "icons");
fs.mkdirSync(outDir, { recursive: true });
const png32 = makeIconPng(32);
const png128 = makeIconPng(128);
const ico = makeIcoFromPng(png128, 128);

fs.writeFileSync(path.join(outDir, "32x32.png"), png32);
fs.writeFileSync(path.join(outDir, "128x128.png"), png128);
fs.writeFileSync(path.join(outDir, "icon.ico"), ico);
console.log("Icons generated in", outDir);
