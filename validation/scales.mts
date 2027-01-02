import Color from "colorjs.io";
import { generateRadixColors } from "./generate-radix-colors.mts";

const hex = (css: string) => new Color(css).to("srgb").toString({ format: "hex" });
const okl = (h: string) => {
  const c = new Color(h).to("oklch");
  return `L${(c.coords[0] * 100).toFixed(1)} C${(c.coords[1] ?? 0).toFixed(3)} H${(c.coords[2] ?? 0).toFixed(0)}`;
};

// Crisp Studio surfaces (ADR 0004, 2027-01-02 update)
const surfaces = {
  lightBg: "#ffffff",
  lightCard: "#ffffff",
  darkBg: "#111317",
  darkCard: "#171a21",
};
console.log("SURFACES");
for (const [k, v] of Object.entries(surfaces)) console.log(`  ${k}: ${v}  (${okl(v)})`);

// Seeds. Gray = cool-neutral slate (OKLCH hue 255, low chroma 0.012) so step 2
// lands directly on #f8f9fb. Cobalt accent uses #2563eb in light and #60a5fa in
// dark; role hues keep their validated OKLCH anchors.
const graySeed = hex("oklch(50% 0.012 255)");
const modeSeeds: Record<"light" | "dark", Record<string, string>> = {
  light: {
    cobalt: "#2563eb", // Crisp Studio Cobalt accent (light)
    gray: graySeed,
    red: hex("oklch(55% 0.19 27)"), // error
    amber: hex("oklch(72% 0.15 75)"), // warning
    green: hex("oklch(56% 0.14 150)"), // success
    blue: hex("oklch(55% 0.12 240)"), // info
  },
  dark: {
    cobalt: "#60a5fa", // Crisp Studio Cobalt accent (dark, paired with #091426 ink)
    gray: graySeed,
    red: hex("oklch(55% 0.19 27)"),
    amber: hex("oklch(72% 0.15 75)"),
    green: hex("oklch(56% 0.14 150)"),
    blue: hex("oklch(55% 0.12 240)"),
  },
};
console.log("\nSEEDS (LIGHT)");
for (const [k, v] of Object.entries(modeSeeds.light)) console.log(`  ${k}: ${v}  (${okl(v)})`);
console.log("\nSEEDS (DARK)");
for (const [k, v] of Object.entries(modeSeeds.dark)) console.log(`  ${k}: ${v}  (${okl(v)})`);

for (const appearance of ["light", "dark"] as const) {
  const background = appearance === "light" ? surfaces.lightBg : surfaces.darkBg;
  const seeds = modeSeeds[appearance];
  console.log(`\n=== ${appearance.toUpperCase()} (bg ${background}) ===`);
  let grayPrinted = false;
  for (const [name, seed] of Object.entries(seeds)) {
    if (name === "gray") continue;
    const r = generateRadixColors({ appearance, accent: seed, gray: seeds.gray, background });
    if (!grayPrinted) {
      console.log(`gray     ${r.grayScale.join(" ")}`);
      grayPrinted = true;
    }
    console.log(`${name.padEnd(8)} ${r.accentScale.join(" ")}`);
  }
}
