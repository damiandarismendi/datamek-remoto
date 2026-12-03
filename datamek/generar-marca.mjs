// Genera todos los íconos y logos de DATAMEK Remoto a partir de datamek/marca/.
// Uso (desde la raíz del repo):  node datamek/generar-marca.mjs <ruta a un node_modules con sharp>
// Requiere "sharp". Los archivos generados se versionan en el repo, así la
// compilación en GitHub no necesita este paso.
import { createRequire } from "module";
import { readFileSync, writeFileSync } from "fs";
import { join, resolve } from "path";

const nm = process.argv[2];
if (!nm) { console.error("Falta la ruta a node_modules con sharp"); process.exit(1); }
const sharp = createRequire(join(resolve(nm), "x.js"))("sharp");
const svg = readFileSync("datamek/marca/icono.svg");
const png = (t) => sharp(svg, { density: 384 }).resize(t, t).png().toBuffer();

async function ico(destino, tamanios) {
  const pngs = await Promise.all(tamanios.map(png));
  const cab = Buffer.alloc(6); cab.writeUInt16LE(0, 0); cab.writeUInt16LE(1, 2); cab.writeUInt16LE(pngs.length, 4);
  let off = 6 + 16 * pngs.length;
  const ent = pngs.map((p, i) => { const e = Buffer.alloc(16), t = tamanios[i];
    e.writeUInt8(t >= 256 ? 0 : t, 0); e.writeUInt8(t >= 256 ? 0 : t, 1); e.writeUInt16LE(1, 4); e.writeUInt16LE(32, 6);
    e.writeUInt32LE(p.length, 8); e.writeUInt32LE(off, 12); off += p.length; return e; });
  writeFileSync(destino, Buffer.concat([cab, ...ent, ...pngs]));
}

const pngs = { "res/icon.png": 1024, "res/mac-icon.png": 1024, "res/32x32.png": 32, "res/64x64.png": 64,
  "res/128x128.png": 128, "res/128x128@2x.png": 256, "flutter/assets/icon.png": 256 };
for (const [f, t] of Object.entries(pngs)) writeFileSync(f, await png(t));
await ico("res/icon.ico", [16, 24, 32, 48, 64, 128, 256]);
await ico("res/tray-icon.ico", [16, 24, 32, 48]);
await ico("flutter/windows/runner/resources/app_icon.ico", [16, 24, 32, 48, 64, 128, 256]);
await ico("flutter/assets/icon.ico", [16, 24, 32, 48, 64, 128, 256]);
writeFileSync("flutter/assets/icon.svg", svg);
writeFileSync("res/scalable.svg", svg);
// Logo de la pantalla principal (máx. 300x60): fondo claro y oscuro.
for (const [o, d] of [["logo_fondo_claro", "logo_light"], ["logo_fondo_oscuro", "logo_dark"]])
  writeFileSync(`flutter/assets/${d}.png`, await sharp(`datamek/marca/${o}.png`).trim().resize({ height: 120 }).png().toBuffer());
writeFileSync("flutter/assets/logo.png", readFileSync("flutter/assets/logo_light.png"));
console.log("Marca DATAMEK generada");

// ---- Android ----
const res = "flutter/android/app/src/main/res";
const dens = { mdpi: 1, hdpi: 1.5, xhdpi: 2, xxhdpi: 3, xxxhdpi: 4 };
const notif = readFileSync("datamek/marca/notificacion.svg");
const circulo = (t) => Buffer.from(`<svg xmlns="http://www.w3.org/2000/svg" width="${t}" height="${t}"><circle cx="${t / 2}" cy="${t / 2}" r="${t / 2}"/></svg>`);
for (const [d, f] of Object.entries(dens)) {
  const t = Math.round(48 * f), fg = Math.round(108 * f), n = Math.round(24 * f);
  writeFileSync(`${res}/mipmap-${d}/ic_launcher.png`, await png(t));
  writeFileSync(`${res}/mipmap-${d}/ic_launcher_round.png`,
    await sharp(await png(t)).composite([{ input: circulo(t), blend: "dest-in" }]).png().toBuffer());
  // Ícono adaptable: el dibujo ocupa el 66 % central (zona segura de Android).
  const interior = Math.round(fg * 0.66);
  writeFileSync(`${res}/mipmap-${d}/ic_launcher_foreground.png`,
    await sharp({ create: { width: fg, height: fg, channels: 4, background: { r: 0, g: 0, b: 0, alpha: 0 } } })
      .composite([{ input: await png(interior), gravity: "center" }]).png().toBuffer());
  writeFileSync(`${res}/mipmap-${d}/ic_stat_logo.png`, await sharp(notif, { density: 384 }).resize(n, n).png().toBuffer());
}
console.log("Íconos de Android generados");
