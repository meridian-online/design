// Emit Rust const blocks for meridian-design from the validated Crisp Studio scales
// produced by `validation/scales.mts` (ADR 0007, 2027-01-02 update).
const S = {
  gray_light: "fbfcfd f8f9fb eef0f3 e6e8ec dee1e5 d6dadf cacfd5 b6bcc4 888e96 7e848b 60656b 1d2023",
  gray_dark: "121314 191a1b 212325 282a2c 2f3134 373a3e 44484c 5c6167 696f75 777c82 b0b4b9 edeeef",
  cobalt_light: "fcfdfe f6f9ff ebf2ff dceaff cbe0ff b7d3ff 9fc0ff 7da7f8 2563eb 2057d1 255dd7 152e63",
  cobalt_dark: "0c131c 111924 122842 10325b 183f6c 244c7d 2f5c92 396eae 60a5fa 5599ed 83b7f9 cfe3fc",
  red_light: "fffcfc fff8f7 feece9 ffdcd7 ffcec8 fcbfb7 f3aba2 e99187 c9302d b91c1e cc332f 621c18",
  red_dark: "1a100f 221210 410b09 5a0001 6c0004 7f0f11 9a221f c62d2b c9302d b91c1e ff9083 ffcec6",
  amber_light: "fefdfb fff8e8 ffefc7 ffe5ae ffda92 ffcb6e f6b95d e6a125 da950b ce8a00 a66900 4b3718",
  amber_dark: "15120f 1d1812 2c2112 3a270a 47300a 563c14 6a4c1d 886122 da950b ce8a00 ebb15b f9e1c1",
  green_light: "fbfefb f5fbf6 e7f7e9 d7f1dc c5e9cb aedeb7 8fcf9c 5fba76 218a45 057c38 10803c 1e3c25",
  green_dark: "0d160e 121b13 142c1a 0d3d1c 104b24 125b2b 136c33 0e7f3b 218a45 057c38 6fd087 aaf7ba",
  blue_light: "fafdff f2faff e3f5ff d3eeff c1e4fe acd8f7 91c7ee 65b0e3 1479b0 006ba1 0473a9 183e56",
  blue_dark: "08141d 0c1b26 052a40 003755 004568 0a547c 146694 177bb2 1479b0 1c6b99 78c3f7 c9edff",
};
const V = {
  categorical_light: "0083c4 cca124 31aa8c c13c3b 6a55b8 dd7b2b bf62ad 47944c",
  categorical_dark: "0b89c8 b68f1b 31aa8c c74b47 7b69c6 b45c03 b55fa4 47944c",
  sequential_meridian: "c6e4fb a6d7fa 87c8f6 69baf0 4daae6 359bd9 238cc7 1d7cb2 216d9b 285e81 2d4f67 274154 1b3546",
  diverging_blue_arm: "005389 0070a9 478ebc 79abcf a8c9e2", // pole → lightest
  diverging_red_arm: "e3b8b4 d0938d bb6d67 a54743 8d1a1e", // lightest → pole
};
const rgba = (h: string) =>
  `Rgba::from_u8(0x${h.slice(0, 2)}, 0x${h.slice(2, 4)}, 0x${h.slice(4, 6)}, 0xff)`;
const arr = (name: string, hexes: string, ty: string) => {
  const items = hexes.split(" ").map((h) => `    ${rgba(h)}, // #${h}`);
  return `pub const ${name}: ${ty} = [\n${items.join("\n")}\n];`;
};
console.log("// scales");
for (const [k, v] of Object.entries(S)) console.log(arr(k.toUpperCase(), v, "[Rgba; 12]") + "\n");
console.log("// viz");
console.log(arr("CATEGORICAL_LIGHT", V.categorical_light, "[Rgba; 8]") + "\n");
console.log(arr("CATEGORICAL_DARK", V.categorical_dark, "[Rgba; 8]") + "\n");
console.log(arr("SEQUENTIAL_MERIDIAN", V.sequential_meridian, "[Rgba; 13]") + "\n");
console.log(arr("DIVERGING_BLUE_ARM", V.diverging_blue_arm, "[Rgba; 5]") + "\n");
console.log(arr("DIVERGING_RED_ARM", V.diverging_red_arm, "[Rgba; 5]") + "\n");
