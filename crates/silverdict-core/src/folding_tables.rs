// AUTO-GENERATED from inc_case_folding.hh / inc_diacritic_folding.hh / folding.cc
// by tools/generate_folding_tables.py. Do not edit by hand.

pub const FOLD_CASE_MAX_OUT: usize = 3;

/// Full case folding (ligatures decomposed). Returns number of u32s written.
pub fn fold_case(input: u32, out: &mut [u32; FOLD_CASE_MAX_OUT]) -> usize {
    match input {
        0x41 => { out[0] = 0x61; 1 }
        0x42 => { out[0] = 0x62; 1 }
        0x43 => { out[0] = 0x63; 1 }
        0x44 => { out[0] = 0x64; 1 }
        0x45 => { out[0] = 0x65; 1 }
        0x46 => { out[0] = 0x66; 1 }
        0x47 => { out[0] = 0x67; 1 }
        0x48 => { out[0] = 0x68; 1 }
        0x49 => { out[0] = 0x69; 1 }
        0x4a => { out[0] = 0x6a; 1 }
        0x4b => { out[0] = 0x6b; 1 }
        0x4c => { out[0] = 0x6c; 1 }
        0x4d => { out[0] = 0x6d; 1 }
        0x4e => { out[0] = 0x6e; 1 }
        0x4f => { out[0] = 0x6f; 1 }
        0x50 => { out[0] = 0x70; 1 }
        0x51 => { out[0] = 0x71; 1 }
        0x52 => { out[0] = 0x72; 1 }
        0x53 => { out[0] = 0x73; 1 }
        0x54 => { out[0] = 0x74; 1 }
        0x55 => { out[0] = 0x75; 1 }
        0x56 => { out[0] = 0x76; 1 }
        0x57 => { out[0] = 0x77; 1 }
        0x58 => { out[0] = 0x78; 1 }
        0x59 => { out[0] = 0x79; 1 }
        0x5a => { out[0] = 0x7a; 1 }
        0xb5 => { out[0] = 0x3bc; 1 }
        0xc0 => { out[0] = 0xe0; 1 }
        0xc1 => { out[0] = 0xe1; 1 }
        0xc2 => { out[0] = 0xe2; 1 }
        0xc3 => { out[0] = 0xe3; 1 }
        0xc4 => { out[0] = 0xe4; 1 }
        0xc5 => { out[0] = 0xe5; 1 }
        0xc6 => { out[0] = 0xe6; 1 }
        0xc7 => { out[0] = 0xe7; 1 }
        0xc8 => { out[0] = 0xe8; 1 }
        0xc9 => { out[0] = 0xe9; 1 }
        0xca => { out[0] = 0xea; 1 }
        0xcb => { out[0] = 0xeb; 1 }
        0xcc => { out[0] = 0xec; 1 }
        0xcd => { out[0] = 0xed; 1 }
        0xce => { out[0] = 0xee; 1 }
        0xcf => { out[0] = 0xef; 1 }
        0xd0 => { out[0] = 0xf0; 1 }
        0xd1 => { out[0] = 0xf1; 1 }
        0xd2 => { out[0] = 0xf2; 1 }
        0xd3 => { out[0] = 0xf3; 1 }
        0xd4 => { out[0] = 0xf4; 1 }
        0xd5 => { out[0] = 0xf5; 1 }
        0xd6 => { out[0] = 0xf6; 1 }
        0xd8 => { out[0] = 0xf8; 1 }
        0xd9 => { out[0] = 0xf9; 1 }
        0xda => { out[0] = 0xfa; 1 }
        0xdb => { out[0] = 0xfb; 1 }
        0xdc => { out[0] = 0xfc; 1 }
        0xdd => { out[0] = 0xfd; 1 }
        0xde => { out[0] = 0xfe; 1 }
        0xdf => { out[0] = 0x73; out[1] = 0x73; 2 }
        0x100 => { out[0] = 0x101; 1 }
        0x102 => { out[0] = 0x103; 1 }
        0x104 => { out[0] = 0x105; 1 }
        0x106 => { out[0] = 0x107; 1 }
        0x108 => { out[0] = 0x109; 1 }
        0x10a => { out[0] = 0x10b; 1 }
        0x10c => { out[0] = 0x10d; 1 }
        0x10e => { out[0] = 0x10f; 1 }
        0x110 => { out[0] = 0x111; 1 }
        0x112 => { out[0] = 0x113; 1 }
        0x114 => { out[0] = 0x115; 1 }
        0x116 => { out[0] = 0x117; 1 }
        0x118 => { out[0] = 0x119; 1 }
        0x11a => { out[0] = 0x11b; 1 }
        0x11c => { out[0] = 0x11d; 1 }
        0x11e => { out[0] = 0x11f; 1 }
        0x120 => { out[0] = 0x121; 1 }
        0x122 => { out[0] = 0x123; 1 }
        0x124 => { out[0] = 0x125; 1 }
        0x126 => { out[0] = 0x127; 1 }
        0x128 => { out[0] = 0x129; 1 }
        0x12a => { out[0] = 0x12b; 1 }
        0x12c => { out[0] = 0x12d; 1 }
        0x12e => { out[0] = 0x12f; 1 }
        0x130 => { out[0] = 0x69; out[1] = 0x307; 2 }
        0x132 => { out[0] = 0x133; 1 }
        0x134 => { out[0] = 0x135; 1 }
        0x136 => { out[0] = 0x137; 1 }
        0x139 => { out[0] = 0x13a; 1 }
        0x13b => { out[0] = 0x13c; 1 }
        0x13d => { out[0] = 0x13e; 1 }
        0x13f => { out[0] = 0x140; 1 }
        0x141 => { out[0] = 0x142; 1 }
        0x143 => { out[0] = 0x144; 1 }
        0x145 => { out[0] = 0x146; 1 }
        0x147 => { out[0] = 0x148; 1 }
        0x149 => { out[0] = 0x2bc; out[1] = 0x6e; 2 }
        0x14a => { out[0] = 0x14b; 1 }
        0x14c => { out[0] = 0x14d; 1 }
        0x14e => { out[0] = 0x14f; 1 }
        0x150 => { out[0] = 0x151; 1 }
        0x152 => { out[0] = 0x153; 1 }
        0x154 => { out[0] = 0x155; 1 }
        0x156 => { out[0] = 0x157; 1 }
        0x158 => { out[0] = 0x159; 1 }
        0x15a => { out[0] = 0x15b; 1 }
        0x15c => { out[0] = 0x15d; 1 }
        0x15e => { out[0] = 0x15f; 1 }
        0x160 => { out[0] = 0x161; 1 }
        0x162 => { out[0] = 0x163; 1 }
        0x164 => { out[0] = 0x165; 1 }
        0x166 => { out[0] = 0x167; 1 }
        0x168 => { out[0] = 0x169; 1 }
        0x16a => { out[0] = 0x16b; 1 }
        0x16c => { out[0] = 0x16d; 1 }
        0x16e => { out[0] = 0x16f; 1 }
        0x170 => { out[0] = 0x171; 1 }
        0x172 => { out[0] = 0x173; 1 }
        0x174 => { out[0] = 0x175; 1 }
        0x176 => { out[0] = 0x177; 1 }
        0x178 => { out[0] = 0xff; 1 }
        0x179 => { out[0] = 0x17a; 1 }
        0x17b => { out[0] = 0x17c; 1 }
        0x17d => { out[0] = 0x17e; 1 }
        0x17f => { out[0] = 0x73; 1 }
        0x181 => { out[0] = 0x253; 1 }
        0x182 => { out[0] = 0x183; 1 }
        0x184 => { out[0] = 0x185; 1 }
        0x186 => { out[0] = 0x254; 1 }
        0x187 => { out[0] = 0x188; 1 }
        0x189 => { out[0] = 0x256; 1 }
        0x18a => { out[0] = 0x257; 1 }
        0x18b => { out[0] = 0x18c; 1 }
        0x18e => { out[0] = 0x1dd; 1 }
        0x18f => { out[0] = 0x259; 1 }
        0x190 => { out[0] = 0x25b; 1 }
        0x191 => { out[0] = 0x192; 1 }
        0x193 => { out[0] = 0x260; 1 }
        0x194 => { out[0] = 0x263; 1 }
        0x196 => { out[0] = 0x269; 1 }
        0x197 => { out[0] = 0x268; 1 }
        0x198 => { out[0] = 0x199; 1 }
        0x19c => { out[0] = 0x26f; 1 }
        0x19d => { out[0] = 0x272; 1 }
        0x19f => { out[0] = 0x275; 1 }
        0x1a0 => { out[0] = 0x1a1; 1 }
        0x1a2 => { out[0] = 0x1a3; 1 }
        0x1a4 => { out[0] = 0x1a5; 1 }
        0x1a6 => { out[0] = 0x280; 1 }
        0x1a7 => { out[0] = 0x1a8; 1 }
        0x1a9 => { out[0] = 0x283; 1 }
        0x1ac => { out[0] = 0x1ad; 1 }
        0x1ae => { out[0] = 0x288; 1 }
        0x1af => { out[0] = 0x1b0; 1 }
        0x1b1 => { out[0] = 0x28a; 1 }
        0x1b2 => { out[0] = 0x28b; 1 }
        0x1b3 => { out[0] = 0x1b4; 1 }
        0x1b5 => { out[0] = 0x1b6; 1 }
        0x1b7 => { out[0] = 0x292; 1 }
        0x1b8 => { out[0] = 0x1b9; 1 }
        0x1bc => { out[0] = 0x1bd; 1 }
        0x1c4 => { out[0] = 0x1c6; 1 }
        0x1c5 => { out[0] = 0x1c6; 1 }
        0x1c7 => { out[0] = 0x1c9; 1 }
        0x1c8 => { out[0] = 0x1c9; 1 }
        0x1ca => { out[0] = 0x1cc; 1 }
        0x1cb => { out[0] = 0x1cc; 1 }
        0x1cd => { out[0] = 0x1ce; 1 }
        0x1cf => { out[0] = 0x1d0; 1 }
        0x1d1 => { out[0] = 0x1d2; 1 }
        0x1d3 => { out[0] = 0x1d4; 1 }
        0x1d5 => { out[0] = 0x1d6; 1 }
        0x1d7 => { out[0] = 0x1d8; 1 }
        0x1d9 => { out[0] = 0x1da; 1 }
        0x1db => { out[0] = 0x1dc; 1 }
        0x1de => { out[0] = 0x1df; 1 }
        0x1e0 => { out[0] = 0x1e1; 1 }
        0x1e2 => { out[0] = 0x1e3; 1 }
        0x1e4 => { out[0] = 0x1e5; 1 }
        0x1e6 => { out[0] = 0x1e7; 1 }
        0x1e8 => { out[0] = 0x1e9; 1 }
        0x1ea => { out[0] = 0x1eb; 1 }
        0x1ec => { out[0] = 0x1ed; 1 }
        0x1ee => { out[0] = 0x1ef; 1 }
        0x1f0 => { out[0] = 0x6a; out[1] = 0x30c; 2 }
        0x1f1 => { out[0] = 0x1f3; 1 }
        0x1f2 => { out[0] = 0x1f3; 1 }
        0x1f4 => { out[0] = 0x1f5; 1 }
        0x1f6 => { out[0] = 0x195; 1 }
        0x1f7 => { out[0] = 0x1bf; 1 }
        0x1f8 => { out[0] = 0x1f9; 1 }
        0x1fa => { out[0] = 0x1fb; 1 }
        0x1fc => { out[0] = 0x1fd; 1 }
        0x1fe => { out[0] = 0x1ff; 1 }
        0x200 => { out[0] = 0x201; 1 }
        0x202 => { out[0] = 0x203; 1 }
        0x204 => { out[0] = 0x205; 1 }
        0x206 => { out[0] = 0x207; 1 }
        0x208 => { out[0] = 0x209; 1 }
        0x20a => { out[0] = 0x20b; 1 }
        0x20c => { out[0] = 0x20d; 1 }
        0x20e => { out[0] = 0x20f; 1 }
        0x210 => { out[0] = 0x211; 1 }
        0x212 => { out[0] = 0x213; 1 }
        0x214 => { out[0] = 0x215; 1 }
        0x216 => { out[0] = 0x217; 1 }
        0x218 => { out[0] = 0x219; 1 }
        0x21a => { out[0] = 0x21b; 1 }
        0x21c => { out[0] = 0x21d; 1 }
        0x21e => { out[0] = 0x21f; 1 }
        0x220 => { out[0] = 0x19e; 1 }
        0x222 => { out[0] = 0x223; 1 }
        0x224 => { out[0] = 0x225; 1 }
        0x226 => { out[0] = 0x227; 1 }
        0x228 => { out[0] = 0x229; 1 }
        0x22a => { out[0] = 0x22b; 1 }
        0x22c => { out[0] = 0x22d; 1 }
        0x22e => { out[0] = 0x22f; 1 }
        0x230 => { out[0] = 0x231; 1 }
        0x232 => { out[0] = 0x233; 1 }
        0x23a => { out[0] = 0x2c65; 1 }
        0x23b => { out[0] = 0x23c; 1 }
        0x23d => { out[0] = 0x19a; 1 }
        0x23e => { out[0] = 0x2c66; 1 }
        0x241 => { out[0] = 0x242; 1 }
        0x243 => { out[0] = 0x180; 1 }
        0x244 => { out[0] = 0x289; 1 }
        0x245 => { out[0] = 0x28c; 1 }
        0x246 => { out[0] = 0x247; 1 }
        0x248 => { out[0] = 0x249; 1 }
        0x24a => { out[0] = 0x24b; 1 }
        0x24c => { out[0] = 0x24d; 1 }
        0x24e => { out[0] = 0x24f; 1 }
        0x345 => { out[0] = 0x3b9; 1 }
        0x370 => { out[0] = 0x371; 1 }
        0x372 => { out[0] = 0x373; 1 }
        0x376 => { out[0] = 0x377; 1 }
        0x386 => { out[0] = 0x3ac; 1 }
        0x388 => { out[0] = 0x3ad; 1 }
        0x389 => { out[0] = 0x3ae; 1 }
        0x38a => { out[0] = 0x3af; 1 }
        0x38c => { out[0] = 0x3cc; 1 }
        0x38e => { out[0] = 0x3cd; 1 }
        0x38f => { out[0] = 0x3ce; 1 }
        0x390 => { out[0] = 0x3b9; out[1] = 0x308; out[2] = 0x301; 3 }
        0x391 => { out[0] = 0x3b1; 1 }
        0x392 => { out[0] = 0x3b2; 1 }
        0x393 => { out[0] = 0x3b3; 1 }
        0x394 => { out[0] = 0x3b4; 1 }
        0x395 => { out[0] = 0x3b5; 1 }
        0x396 => { out[0] = 0x3b6; 1 }
        0x397 => { out[0] = 0x3b7; 1 }
        0x398 => { out[0] = 0x3b8; 1 }
        0x399 => { out[0] = 0x3b9; 1 }
        0x39a => { out[0] = 0x3ba; 1 }
        0x39b => { out[0] = 0x3bb; 1 }
        0x39c => { out[0] = 0x3bc; 1 }
        0x39d => { out[0] = 0x3bd; 1 }
        0x39e => { out[0] = 0x3be; 1 }
        0x39f => { out[0] = 0x3bf; 1 }
        0x3a0 => { out[0] = 0x3c0; 1 }
        0x3a1 => { out[0] = 0x3c1; 1 }
        0x3a3 => { out[0] = 0x3c3; 1 }
        0x3a4 => { out[0] = 0x3c4; 1 }
        0x3a5 => { out[0] = 0x3c5; 1 }
        0x3a6 => { out[0] = 0x3c6; 1 }
        0x3a7 => { out[0] = 0x3c7; 1 }
        0x3a8 => { out[0] = 0x3c8; 1 }
        0x3a9 => { out[0] = 0x3c9; 1 }
        0x3aa => { out[0] = 0x3ca; 1 }
        0x3ab => { out[0] = 0x3cb; 1 }
        0x3b0 => { out[0] = 0x3c5; out[1] = 0x308; out[2] = 0x301; 3 }
        0x3c2 => { out[0] = 0x3c3; 1 }
        0x3cf => { out[0] = 0x3d7; 1 }
        0x3d0 => { out[0] = 0x3b2; 1 }
        0x3d1 => { out[0] = 0x3b8; 1 }
        0x3d5 => { out[0] = 0x3c6; 1 }
        0x3d6 => { out[0] = 0x3c0; 1 }
        0x3d8 => { out[0] = 0x3d9; 1 }
        0x3da => { out[0] = 0x3db; 1 }
        0x3dc => { out[0] = 0x3dd; 1 }
        0x3de => { out[0] = 0x3df; 1 }
        0x3e0 => { out[0] = 0x3e1; 1 }
        0x3e2 => { out[0] = 0x3e3; 1 }
        0x3e4 => { out[0] = 0x3e5; 1 }
        0x3e6 => { out[0] = 0x3e7; 1 }
        0x3e8 => { out[0] = 0x3e9; 1 }
        0x3ea => { out[0] = 0x3eb; 1 }
        0x3ec => { out[0] = 0x3ed; 1 }
        0x3ee => { out[0] = 0x3ef; 1 }
        0x3f0 => { out[0] = 0x3ba; 1 }
        0x3f1 => { out[0] = 0x3c1; 1 }
        0x3f4 => { out[0] = 0x3b8; 1 }
        0x3f5 => { out[0] = 0x3b5; 1 }
        0x3f7 => { out[0] = 0x3f8; 1 }
        0x3f9 => { out[0] = 0x3f2; 1 }
        0x3fa => { out[0] = 0x3fb; 1 }
        0x3fd => { out[0] = 0x37b; 1 }
        0x3fe => { out[0] = 0x37c; 1 }
        0x3ff => { out[0] = 0x37d; 1 }
        0x400 => { out[0] = 0x450; 1 }
        0x401 => { out[0] = 0x451; 1 }
        0x402 => { out[0] = 0x452; 1 }
        0x403 => { out[0] = 0x453; 1 }
        0x404 => { out[0] = 0x454; 1 }
        0x405 => { out[0] = 0x455; 1 }
        0x406 => { out[0] = 0x456; 1 }
        0x407 => { out[0] = 0x457; 1 }
        0x408 => { out[0] = 0x458; 1 }
        0x409 => { out[0] = 0x459; 1 }
        0x40a => { out[0] = 0x45a; 1 }
        0x40b => { out[0] = 0x45b; 1 }
        0x40c => { out[0] = 0x45c; 1 }
        0x40d => { out[0] = 0x45d; 1 }
        0x40e => { out[0] = 0x45e; 1 }
        0x40f => { out[0] = 0x45f; 1 }
        0x410 => { out[0] = 0x430; 1 }
        0x411 => { out[0] = 0x431; 1 }
        0x412 => { out[0] = 0x432; 1 }
        0x413 => { out[0] = 0x433; 1 }
        0x414 => { out[0] = 0x434; 1 }
        0x415 => { out[0] = 0x435; 1 }
        0x416 => { out[0] = 0x436; 1 }
        0x417 => { out[0] = 0x437; 1 }
        0x418 => { out[0] = 0x438; 1 }
        0x419 => { out[0] = 0x439; 1 }
        0x41a => { out[0] = 0x43a; 1 }
        0x41b => { out[0] = 0x43b; 1 }
        0x41c => { out[0] = 0x43c; 1 }
        0x41d => { out[0] = 0x43d; 1 }
        0x41e => { out[0] = 0x43e; 1 }
        0x41f => { out[0] = 0x43f; 1 }
        0x420 => { out[0] = 0x440; 1 }
        0x421 => { out[0] = 0x441; 1 }
        0x422 => { out[0] = 0x442; 1 }
        0x423 => { out[0] = 0x443; 1 }
        0x424 => { out[0] = 0x444; 1 }
        0x425 => { out[0] = 0x445; 1 }
        0x426 => { out[0] = 0x446; 1 }
        0x427 => { out[0] = 0x447; 1 }
        0x428 => { out[0] = 0x448; 1 }
        0x429 => { out[0] = 0x449; 1 }
        0x42a => { out[0] = 0x44a; 1 }
        0x42b => { out[0] = 0x44b; 1 }
        0x42c => { out[0] = 0x44c; 1 }
        0x42d => { out[0] = 0x44d; 1 }
        0x42e => { out[0] = 0x44e; 1 }
        0x42f => { out[0] = 0x44f; 1 }
        0x460 => { out[0] = 0x461; 1 }
        0x462 => { out[0] = 0x463; 1 }
        0x464 => { out[0] = 0x465; 1 }
        0x466 => { out[0] = 0x467; 1 }
        0x468 => { out[0] = 0x469; 1 }
        0x46a => { out[0] = 0x46b; 1 }
        0x46c => { out[0] = 0x46d; 1 }
        0x46e => { out[0] = 0x46f; 1 }
        0x470 => { out[0] = 0x471; 1 }
        0x472 => { out[0] = 0x473; 1 }
        0x474 => { out[0] = 0x475; 1 }
        0x476 => { out[0] = 0x477; 1 }
        0x478 => { out[0] = 0x479; 1 }
        0x47a => { out[0] = 0x47b; 1 }
        0x47c => { out[0] = 0x47d; 1 }
        0x47e => { out[0] = 0x47f; 1 }
        0x480 => { out[0] = 0x481; 1 }
        0x48a => { out[0] = 0x48b; 1 }
        0x48c => { out[0] = 0x48d; 1 }
        0x48e => { out[0] = 0x48f; 1 }
        0x490 => { out[0] = 0x491; 1 }
        0x492 => { out[0] = 0x493; 1 }
        0x494 => { out[0] = 0x495; 1 }
        0x496 => { out[0] = 0x497; 1 }
        0x498 => { out[0] = 0x499; 1 }
        0x49a => { out[0] = 0x49b; 1 }
        0x49c => { out[0] = 0x49d; 1 }
        0x49e => { out[0] = 0x49f; 1 }
        0x4a0 => { out[0] = 0x4a1; 1 }
        0x4a2 => { out[0] = 0x4a3; 1 }
        0x4a4 => { out[0] = 0x4a5; 1 }
        0x4a6 => { out[0] = 0x4a7; 1 }
        0x4a8 => { out[0] = 0x4a9; 1 }
        0x4aa => { out[0] = 0x4ab; 1 }
        0x4ac => { out[0] = 0x4ad; 1 }
        0x4ae => { out[0] = 0x4af; 1 }
        0x4b0 => { out[0] = 0x4b1; 1 }
        0x4b2 => { out[0] = 0x4b3; 1 }
        0x4b4 => { out[0] = 0x4b5; 1 }
        0x4b6 => { out[0] = 0x4b7; 1 }
        0x4b8 => { out[0] = 0x4b9; 1 }
        0x4ba => { out[0] = 0x4bb; 1 }
        0x4bc => { out[0] = 0x4bd; 1 }
        0x4be => { out[0] = 0x4bf; 1 }
        0x4c0 => { out[0] = 0x4cf; 1 }
        0x4c1 => { out[0] = 0x4c2; 1 }
        0x4c3 => { out[0] = 0x4c4; 1 }
        0x4c5 => { out[0] = 0x4c6; 1 }
        0x4c7 => { out[0] = 0x4c8; 1 }
        0x4c9 => { out[0] = 0x4ca; 1 }
        0x4cb => { out[0] = 0x4cc; 1 }
        0x4cd => { out[0] = 0x4ce; 1 }
        0x4d0 => { out[0] = 0x4d1; 1 }
        0x4d2 => { out[0] = 0x4d3; 1 }
        0x4d4 => { out[0] = 0x4d5; 1 }
        0x4d6 => { out[0] = 0x4d7; 1 }
        0x4d8 => { out[0] = 0x4d9; 1 }
        0x4da => { out[0] = 0x4db; 1 }
        0x4dc => { out[0] = 0x4dd; 1 }
        0x4de => { out[0] = 0x4df; 1 }
        0x4e0 => { out[0] = 0x4e1; 1 }
        0x4e2 => { out[0] = 0x4e3; 1 }
        0x4e4 => { out[0] = 0x4e5; 1 }
        0x4e6 => { out[0] = 0x4e7; 1 }
        0x4e8 => { out[0] = 0x4e9; 1 }
        0x4ea => { out[0] = 0x4eb; 1 }
        0x4ec => { out[0] = 0x4ed; 1 }
        0x4ee => { out[0] = 0x4ef; 1 }
        0x4f0 => { out[0] = 0x4f1; 1 }
        0x4f2 => { out[0] = 0x4f3; 1 }
        0x4f4 => { out[0] = 0x4f5; 1 }
        0x4f6 => { out[0] = 0x4f7; 1 }
        0x4f8 => { out[0] = 0x4f9; 1 }
        0x4fa => { out[0] = 0x4fb; 1 }
        0x4fc => { out[0] = 0x4fd; 1 }
        0x4fe => { out[0] = 0x4ff; 1 }
        0x500 => { out[0] = 0x501; 1 }
        0x502 => { out[0] = 0x503; 1 }
        0x504 => { out[0] = 0x505; 1 }
        0x506 => { out[0] = 0x507; 1 }
        0x508 => { out[0] = 0x509; 1 }
        0x50a => { out[0] = 0x50b; 1 }
        0x50c => { out[0] = 0x50d; 1 }
        0x50e => { out[0] = 0x50f; 1 }
        0x510 => { out[0] = 0x511; 1 }
        0x512 => { out[0] = 0x513; 1 }
        0x514 => { out[0] = 0x515; 1 }
        0x516 => { out[0] = 0x517; 1 }
        0x518 => { out[0] = 0x519; 1 }
        0x51a => { out[0] = 0x51b; 1 }
        0x51c => { out[0] = 0x51d; 1 }
        0x51e => { out[0] = 0x51f; 1 }
        0x520 => { out[0] = 0x521; 1 }
        0x522 => { out[0] = 0x523; 1 }
        0x524 => { out[0] = 0x525; 1 }
        0x531 => { out[0] = 0x561; 1 }
        0x532 => { out[0] = 0x562; 1 }
        0x533 => { out[0] = 0x563; 1 }
        0x534 => { out[0] = 0x564; 1 }
        0x535 => { out[0] = 0x565; 1 }
        0x536 => { out[0] = 0x566; 1 }
        0x537 => { out[0] = 0x567; 1 }
        0x538 => { out[0] = 0x568; 1 }
        0x539 => { out[0] = 0x569; 1 }
        0x53a => { out[0] = 0x56a; 1 }
        0x53b => { out[0] = 0x56b; 1 }
        0x53c => { out[0] = 0x56c; 1 }
        0x53d => { out[0] = 0x56d; 1 }
        0x53e => { out[0] = 0x56e; 1 }
        0x53f => { out[0] = 0x56f; 1 }
        0x540 => { out[0] = 0x570; 1 }
        0x541 => { out[0] = 0x571; 1 }
        0x542 => { out[0] = 0x572; 1 }
        0x543 => { out[0] = 0x573; 1 }
        0x544 => { out[0] = 0x574; 1 }
        0x545 => { out[0] = 0x575; 1 }
        0x546 => { out[0] = 0x576; 1 }
        0x547 => { out[0] = 0x577; 1 }
        0x548 => { out[0] = 0x578; 1 }
        0x549 => { out[0] = 0x579; 1 }
        0x54a => { out[0] = 0x57a; 1 }
        0x54b => { out[0] = 0x57b; 1 }
        0x54c => { out[0] = 0x57c; 1 }
        0x54d => { out[0] = 0x57d; 1 }
        0x54e => { out[0] = 0x57e; 1 }
        0x54f => { out[0] = 0x57f; 1 }
        0x550 => { out[0] = 0x580; 1 }
        0x551 => { out[0] = 0x581; 1 }
        0x552 => { out[0] = 0x582; 1 }
        0x553 => { out[0] = 0x583; 1 }
        0x554 => { out[0] = 0x584; 1 }
        0x555 => { out[0] = 0x585; 1 }
        0x556 => { out[0] = 0x586; 1 }
        0x587 => { out[0] = 0x565; out[1] = 0x582; 2 }
        0x10a0 => { out[0] = 0x2d00; 1 }
        0x10a1 => { out[0] = 0x2d01; 1 }
        0x10a2 => { out[0] = 0x2d02; 1 }
        0x10a3 => { out[0] = 0x2d03; 1 }
        0x10a4 => { out[0] = 0x2d04; 1 }
        0x10a5 => { out[0] = 0x2d05; 1 }
        0x10a6 => { out[0] = 0x2d06; 1 }
        0x10a7 => { out[0] = 0x2d07; 1 }
        0x10a8 => { out[0] = 0x2d08; 1 }
        0x10a9 => { out[0] = 0x2d09; 1 }
        0x10aa => { out[0] = 0x2d0a; 1 }
        0x10ab => { out[0] = 0x2d0b; 1 }
        0x10ac => { out[0] = 0x2d0c; 1 }
        0x10ad => { out[0] = 0x2d0d; 1 }
        0x10ae => { out[0] = 0x2d0e; 1 }
        0x10af => { out[0] = 0x2d0f; 1 }
        0x10b0 => { out[0] = 0x2d10; 1 }
        0x10b1 => { out[0] = 0x2d11; 1 }
        0x10b2 => { out[0] = 0x2d12; 1 }
        0x10b3 => { out[0] = 0x2d13; 1 }
        0x10b4 => { out[0] = 0x2d14; 1 }
        0x10b5 => { out[0] = 0x2d15; 1 }
        0x10b6 => { out[0] = 0x2d16; 1 }
        0x10b7 => { out[0] = 0x2d17; 1 }
        0x10b8 => { out[0] = 0x2d18; 1 }
        0x10b9 => { out[0] = 0x2d19; 1 }
        0x10ba => { out[0] = 0x2d1a; 1 }
        0x10bb => { out[0] = 0x2d1b; 1 }
        0x10bc => { out[0] = 0x2d1c; 1 }
        0x10bd => { out[0] = 0x2d1d; 1 }
        0x10be => { out[0] = 0x2d1e; 1 }
        0x10bf => { out[0] = 0x2d1f; 1 }
        0x10c0 => { out[0] = 0x2d20; 1 }
        0x10c1 => { out[0] = 0x2d21; 1 }
        0x10c2 => { out[0] = 0x2d22; 1 }
        0x10c3 => { out[0] = 0x2d23; 1 }
        0x10c4 => { out[0] = 0x2d24; 1 }
        0x10c5 => { out[0] = 0x2d25; 1 }
        0x1e00 => { out[0] = 0x1e01; 1 }
        0x1e02 => { out[0] = 0x1e03; 1 }
        0x1e04 => { out[0] = 0x1e05; 1 }
        0x1e06 => { out[0] = 0x1e07; 1 }
        0x1e08 => { out[0] = 0x1e09; 1 }
        0x1e0a => { out[0] = 0x1e0b; 1 }
        0x1e0c => { out[0] = 0x1e0d; 1 }
        0x1e0e => { out[0] = 0x1e0f; 1 }
        0x1e10 => { out[0] = 0x1e11; 1 }
        0x1e12 => { out[0] = 0x1e13; 1 }
        0x1e14 => { out[0] = 0x1e15; 1 }
        0x1e16 => { out[0] = 0x1e17; 1 }
        0x1e18 => { out[0] = 0x1e19; 1 }
        0x1e1a => { out[0] = 0x1e1b; 1 }
        0x1e1c => { out[0] = 0x1e1d; 1 }
        0x1e1e => { out[0] = 0x1e1f; 1 }
        0x1e20 => { out[0] = 0x1e21; 1 }
        0x1e22 => { out[0] = 0x1e23; 1 }
        0x1e24 => { out[0] = 0x1e25; 1 }
        0x1e26 => { out[0] = 0x1e27; 1 }
        0x1e28 => { out[0] = 0x1e29; 1 }
        0x1e2a => { out[0] = 0x1e2b; 1 }
        0x1e2c => { out[0] = 0x1e2d; 1 }
        0x1e2e => { out[0] = 0x1e2f; 1 }
        0x1e30 => { out[0] = 0x1e31; 1 }
        0x1e32 => { out[0] = 0x1e33; 1 }
        0x1e34 => { out[0] = 0x1e35; 1 }
        0x1e36 => { out[0] = 0x1e37; 1 }
        0x1e38 => { out[0] = 0x1e39; 1 }
        0x1e3a => { out[0] = 0x1e3b; 1 }
        0x1e3c => { out[0] = 0x1e3d; 1 }
        0x1e3e => { out[0] = 0x1e3f; 1 }
        0x1e40 => { out[0] = 0x1e41; 1 }
        0x1e42 => { out[0] = 0x1e43; 1 }
        0x1e44 => { out[0] = 0x1e45; 1 }
        0x1e46 => { out[0] = 0x1e47; 1 }
        0x1e48 => { out[0] = 0x1e49; 1 }
        0x1e4a => { out[0] = 0x1e4b; 1 }
        0x1e4c => { out[0] = 0x1e4d; 1 }
        0x1e4e => { out[0] = 0x1e4f; 1 }
        0x1e50 => { out[0] = 0x1e51; 1 }
        0x1e52 => { out[0] = 0x1e53; 1 }
        0x1e54 => { out[0] = 0x1e55; 1 }
        0x1e56 => { out[0] = 0x1e57; 1 }
        0x1e58 => { out[0] = 0x1e59; 1 }
        0x1e5a => { out[0] = 0x1e5b; 1 }
        0x1e5c => { out[0] = 0x1e5d; 1 }
        0x1e5e => { out[0] = 0x1e5f; 1 }
        0x1e60 => { out[0] = 0x1e61; 1 }
        0x1e62 => { out[0] = 0x1e63; 1 }
        0x1e64 => { out[0] = 0x1e65; 1 }
        0x1e66 => { out[0] = 0x1e67; 1 }
        0x1e68 => { out[0] = 0x1e69; 1 }
        0x1e6a => { out[0] = 0x1e6b; 1 }
        0x1e6c => { out[0] = 0x1e6d; 1 }
        0x1e6e => { out[0] = 0x1e6f; 1 }
        0x1e70 => { out[0] = 0x1e71; 1 }
        0x1e72 => { out[0] = 0x1e73; 1 }
        0x1e74 => { out[0] = 0x1e75; 1 }
        0x1e76 => { out[0] = 0x1e77; 1 }
        0x1e78 => { out[0] = 0x1e79; 1 }
        0x1e7a => { out[0] = 0x1e7b; 1 }
        0x1e7c => { out[0] = 0x1e7d; 1 }
        0x1e7e => { out[0] = 0x1e7f; 1 }
        0x1e80 => { out[0] = 0x1e81; 1 }
        0x1e82 => { out[0] = 0x1e83; 1 }
        0x1e84 => { out[0] = 0x1e85; 1 }
        0x1e86 => { out[0] = 0x1e87; 1 }
        0x1e88 => { out[0] = 0x1e89; 1 }
        0x1e8a => { out[0] = 0x1e8b; 1 }
        0x1e8c => { out[0] = 0x1e8d; 1 }
        0x1e8e => { out[0] = 0x1e8f; 1 }
        0x1e90 => { out[0] = 0x1e91; 1 }
        0x1e92 => { out[0] = 0x1e93; 1 }
        0x1e94 => { out[0] = 0x1e95; 1 }
        0x1e96 => { out[0] = 0x68; out[1] = 0x331; 2 }
        0x1e97 => { out[0] = 0x74; out[1] = 0x308; 2 }
        0x1e98 => { out[0] = 0x77; out[1] = 0x30a; 2 }
        0x1e99 => { out[0] = 0x79; out[1] = 0x30a; 2 }
        0x1e9a => { out[0] = 0x61; out[1] = 0x2be; 2 }
        0x1e9b => { out[0] = 0x1e61; 1 }
        0x1e9e => { out[0] = 0x73; out[1] = 0x73; 2 }
        0x1ea0 => { out[0] = 0x1ea1; 1 }
        0x1ea2 => { out[0] = 0x1ea3; 1 }
        0x1ea4 => { out[0] = 0x1ea5; 1 }
        0x1ea6 => { out[0] = 0x1ea7; 1 }
        0x1ea8 => { out[0] = 0x1ea9; 1 }
        0x1eaa => { out[0] = 0x1eab; 1 }
        0x1eac => { out[0] = 0x1ead; 1 }
        0x1eae => { out[0] = 0x1eaf; 1 }
        0x1eb0 => { out[0] = 0x1eb1; 1 }
        0x1eb2 => { out[0] = 0x1eb3; 1 }
        0x1eb4 => { out[0] = 0x1eb5; 1 }
        0x1eb6 => { out[0] = 0x1eb7; 1 }
        0x1eb8 => { out[0] = 0x1eb9; 1 }
        0x1eba => { out[0] = 0x1ebb; 1 }
        0x1ebc => { out[0] = 0x1ebd; 1 }
        0x1ebe => { out[0] = 0x1ebf; 1 }
        0x1ec0 => { out[0] = 0x1ec1; 1 }
        0x1ec2 => { out[0] = 0x1ec3; 1 }
        0x1ec4 => { out[0] = 0x1ec5; 1 }
        0x1ec6 => { out[0] = 0x1ec7; 1 }
        0x1ec8 => { out[0] = 0x1ec9; 1 }
        0x1eca => { out[0] = 0x1ecb; 1 }
        0x1ecc => { out[0] = 0x1ecd; 1 }
        0x1ece => { out[0] = 0x1ecf; 1 }
        0x1ed0 => { out[0] = 0x1ed1; 1 }
        0x1ed2 => { out[0] = 0x1ed3; 1 }
        0x1ed4 => { out[0] = 0x1ed5; 1 }
        0x1ed6 => { out[0] = 0x1ed7; 1 }
        0x1ed8 => { out[0] = 0x1ed9; 1 }
        0x1eda => { out[0] = 0x1edb; 1 }
        0x1edc => { out[0] = 0x1edd; 1 }
        0x1ede => { out[0] = 0x1edf; 1 }
        0x1ee0 => { out[0] = 0x1ee1; 1 }
        0x1ee2 => { out[0] = 0x1ee3; 1 }
        0x1ee4 => { out[0] = 0x1ee5; 1 }
        0x1ee6 => { out[0] = 0x1ee7; 1 }
        0x1ee8 => { out[0] = 0x1ee9; 1 }
        0x1eea => { out[0] = 0x1eeb; 1 }
        0x1eec => { out[0] = 0x1eed; 1 }
        0x1eee => { out[0] = 0x1eef; 1 }
        0x1ef0 => { out[0] = 0x1ef1; 1 }
        0x1ef2 => { out[0] = 0x1ef3; 1 }
        0x1ef4 => { out[0] = 0x1ef5; 1 }
        0x1ef6 => { out[0] = 0x1ef7; 1 }
        0x1ef8 => { out[0] = 0x1ef9; 1 }
        0x1efa => { out[0] = 0x1efb; 1 }
        0x1efc => { out[0] = 0x1efd; 1 }
        0x1efe => { out[0] = 0x1eff; 1 }
        0x1f08 => { out[0] = 0x1f00; 1 }
        0x1f09 => { out[0] = 0x1f01; 1 }
        0x1f0a => { out[0] = 0x1f02; 1 }
        0x1f0b => { out[0] = 0x1f03; 1 }
        0x1f0c => { out[0] = 0x1f04; 1 }
        0x1f0d => { out[0] = 0x1f05; 1 }
        0x1f0e => { out[0] = 0x1f06; 1 }
        0x1f0f => { out[0] = 0x1f07; 1 }
        0x1f18 => { out[0] = 0x1f10; 1 }
        0x1f19 => { out[0] = 0x1f11; 1 }
        0x1f1a => { out[0] = 0x1f12; 1 }
        0x1f1b => { out[0] = 0x1f13; 1 }
        0x1f1c => { out[0] = 0x1f14; 1 }
        0x1f1d => { out[0] = 0x1f15; 1 }
        0x1f28 => { out[0] = 0x1f20; 1 }
        0x1f29 => { out[0] = 0x1f21; 1 }
        0x1f2a => { out[0] = 0x1f22; 1 }
        0x1f2b => { out[0] = 0x1f23; 1 }
        0x1f2c => { out[0] = 0x1f24; 1 }
        0x1f2d => { out[0] = 0x1f25; 1 }
        0x1f2e => { out[0] = 0x1f26; 1 }
        0x1f2f => { out[0] = 0x1f27; 1 }
        0x1f38 => { out[0] = 0x1f30; 1 }
        0x1f39 => { out[0] = 0x1f31; 1 }
        0x1f3a => { out[0] = 0x1f32; 1 }
        0x1f3b => { out[0] = 0x1f33; 1 }
        0x1f3c => { out[0] = 0x1f34; 1 }
        0x1f3d => { out[0] = 0x1f35; 1 }
        0x1f3e => { out[0] = 0x1f36; 1 }
        0x1f3f => { out[0] = 0x1f37; 1 }
        0x1f48 => { out[0] = 0x1f40; 1 }
        0x1f49 => { out[0] = 0x1f41; 1 }
        0x1f4a => { out[0] = 0x1f42; 1 }
        0x1f4b => { out[0] = 0x1f43; 1 }
        0x1f4c => { out[0] = 0x1f44; 1 }
        0x1f4d => { out[0] = 0x1f45; 1 }
        0x1f50 => { out[0] = 0x3c5; out[1] = 0x313; 2 }
        0x1f52 => { out[0] = 0x3c5; out[1] = 0x313; out[2] = 0x300; 3 }
        0x1f54 => { out[0] = 0x3c5; out[1] = 0x313; out[2] = 0x301; 3 }
        0x1f56 => { out[0] = 0x3c5; out[1] = 0x313; out[2] = 0x342; 3 }
        0x1f59 => { out[0] = 0x1f51; 1 }
        0x1f5b => { out[0] = 0x1f53; 1 }
        0x1f5d => { out[0] = 0x1f55; 1 }
        0x1f5f => { out[0] = 0x1f57; 1 }
        0x1f68 => { out[0] = 0x1f60; 1 }
        0x1f69 => { out[0] = 0x1f61; 1 }
        0x1f6a => { out[0] = 0x1f62; 1 }
        0x1f6b => { out[0] = 0x1f63; 1 }
        0x1f6c => { out[0] = 0x1f64; 1 }
        0x1f6d => { out[0] = 0x1f65; 1 }
        0x1f6e => { out[0] = 0x1f66; 1 }
        0x1f6f => { out[0] = 0x1f67; 1 }
        0x1f80 => { out[0] = 0x1f00; out[1] = 0x3b9; 2 }
        0x1f81 => { out[0] = 0x1f01; out[1] = 0x3b9; 2 }
        0x1f82 => { out[0] = 0x1f02; out[1] = 0x3b9; 2 }
        0x1f83 => { out[0] = 0x1f03; out[1] = 0x3b9; 2 }
        0x1f84 => { out[0] = 0x1f04; out[1] = 0x3b9; 2 }
        0x1f85 => { out[0] = 0x1f05; out[1] = 0x3b9; 2 }
        0x1f86 => { out[0] = 0x1f06; out[1] = 0x3b9; 2 }
        0x1f87 => { out[0] = 0x1f07; out[1] = 0x3b9; 2 }
        0x1f88 => { out[0] = 0x1f00; out[1] = 0x3b9; 2 }
        0x1f89 => { out[0] = 0x1f01; out[1] = 0x3b9; 2 }
        0x1f8a => { out[0] = 0x1f02; out[1] = 0x3b9; 2 }
        0x1f8b => { out[0] = 0x1f03; out[1] = 0x3b9; 2 }
        0x1f8c => { out[0] = 0x1f04; out[1] = 0x3b9; 2 }
        0x1f8d => { out[0] = 0x1f05; out[1] = 0x3b9; 2 }
        0x1f8e => { out[0] = 0x1f06; out[1] = 0x3b9; 2 }
        0x1f8f => { out[0] = 0x1f07; out[1] = 0x3b9; 2 }
        0x1f90 => { out[0] = 0x1f20; out[1] = 0x3b9; 2 }
        0x1f91 => { out[0] = 0x1f21; out[1] = 0x3b9; 2 }
        0x1f92 => { out[0] = 0x1f22; out[1] = 0x3b9; 2 }
        0x1f93 => { out[0] = 0x1f23; out[1] = 0x3b9; 2 }
        0x1f94 => { out[0] = 0x1f24; out[1] = 0x3b9; 2 }
        0x1f95 => { out[0] = 0x1f25; out[1] = 0x3b9; 2 }
        0x1f96 => { out[0] = 0x1f26; out[1] = 0x3b9; 2 }
        0x1f97 => { out[0] = 0x1f27; out[1] = 0x3b9; 2 }
        0x1f98 => { out[0] = 0x1f20; out[1] = 0x3b9; 2 }
        0x1f99 => { out[0] = 0x1f21; out[1] = 0x3b9; 2 }
        0x1f9a => { out[0] = 0x1f22; out[1] = 0x3b9; 2 }
        0x1f9b => { out[0] = 0x1f23; out[1] = 0x3b9; 2 }
        0x1f9c => { out[0] = 0x1f24; out[1] = 0x3b9; 2 }
        0x1f9d => { out[0] = 0x1f25; out[1] = 0x3b9; 2 }
        0x1f9e => { out[0] = 0x1f26; out[1] = 0x3b9; 2 }
        0x1f9f => { out[0] = 0x1f27; out[1] = 0x3b9; 2 }
        0x1fa0 => { out[0] = 0x1f60; out[1] = 0x3b9; 2 }
        0x1fa1 => { out[0] = 0x1f61; out[1] = 0x3b9; 2 }
        0x1fa2 => { out[0] = 0x1f62; out[1] = 0x3b9; 2 }
        0x1fa3 => { out[0] = 0x1f63; out[1] = 0x3b9; 2 }
        0x1fa4 => { out[0] = 0x1f64; out[1] = 0x3b9; 2 }
        0x1fa5 => { out[0] = 0x1f65; out[1] = 0x3b9; 2 }
        0x1fa6 => { out[0] = 0x1f66; out[1] = 0x3b9; 2 }
        0x1fa7 => { out[0] = 0x1f67; out[1] = 0x3b9; 2 }
        0x1fa8 => { out[0] = 0x1f60; out[1] = 0x3b9; 2 }
        0x1fa9 => { out[0] = 0x1f61; out[1] = 0x3b9; 2 }
        0x1faa => { out[0] = 0x1f62; out[1] = 0x3b9; 2 }
        0x1fab => { out[0] = 0x1f63; out[1] = 0x3b9; 2 }
        0x1fac => { out[0] = 0x1f64; out[1] = 0x3b9; 2 }
        0x1fad => { out[0] = 0x1f65; out[1] = 0x3b9; 2 }
        0x1fae => { out[0] = 0x1f66; out[1] = 0x3b9; 2 }
        0x1faf => { out[0] = 0x1f67; out[1] = 0x3b9; 2 }
        0x1fb2 => { out[0] = 0x1f70; out[1] = 0x3b9; 2 }
        0x1fb3 => { out[0] = 0x3b1; out[1] = 0x3b9; 2 }
        0x1fb4 => { out[0] = 0x3ac; out[1] = 0x3b9; 2 }
        0x1fb6 => { out[0] = 0x3b1; out[1] = 0x342; 2 }
        0x1fb7 => { out[0] = 0x3b1; out[1] = 0x342; out[2] = 0x3b9; 3 }
        0x1fb8 => { out[0] = 0x1fb0; 1 }
        0x1fb9 => { out[0] = 0x1fb1; 1 }
        0x1fba => { out[0] = 0x1f70; 1 }
        0x1fbb => { out[0] = 0x1f71; 1 }
        0x1fbc => { out[0] = 0x3b1; out[1] = 0x3b9; 2 }
        0x1fbe => { out[0] = 0x3b9; 1 }
        0x1fc2 => { out[0] = 0x1f74; out[1] = 0x3b9; 2 }
        0x1fc3 => { out[0] = 0x3b7; out[1] = 0x3b9; 2 }
        0x1fc4 => { out[0] = 0x3ae; out[1] = 0x3b9; 2 }
        0x1fc6 => { out[0] = 0x3b7; out[1] = 0x342; 2 }
        0x1fc7 => { out[0] = 0x3b7; out[1] = 0x342; out[2] = 0x3b9; 3 }
        0x1fc8 => { out[0] = 0x1f72; 1 }
        0x1fc9 => { out[0] = 0x1f73; 1 }
        0x1fca => { out[0] = 0x1f74; 1 }
        0x1fcb => { out[0] = 0x1f75; 1 }
        0x1fcc => { out[0] = 0x3b7; out[1] = 0x3b9; 2 }
        0x1fd2 => { out[0] = 0x3b9; out[1] = 0x308; out[2] = 0x300; 3 }
        0x1fd3 => { out[0] = 0x3b9; out[1] = 0x308; out[2] = 0x301; 3 }
        0x1fd6 => { out[0] = 0x3b9; out[1] = 0x342; 2 }
        0x1fd7 => { out[0] = 0x3b9; out[1] = 0x308; out[2] = 0x342; 3 }
        0x1fd8 => { out[0] = 0x1fd0; 1 }
        0x1fd9 => { out[0] = 0x1fd1; 1 }
        0x1fda => { out[0] = 0x1f76; 1 }
        0x1fdb => { out[0] = 0x1f77; 1 }
        0x1fe2 => { out[0] = 0x3c5; out[1] = 0x308; out[2] = 0x300; 3 }
        0x1fe3 => { out[0] = 0x3c5; out[1] = 0x308; out[2] = 0x301; 3 }
        0x1fe4 => { out[0] = 0x3c1; out[1] = 0x313; 2 }
        0x1fe6 => { out[0] = 0x3c5; out[1] = 0x342; 2 }
        0x1fe7 => { out[0] = 0x3c5; out[1] = 0x308; out[2] = 0x342; 3 }
        0x1fe8 => { out[0] = 0x1fe0; 1 }
        0x1fe9 => { out[0] = 0x1fe1; 1 }
        0x1fea => { out[0] = 0x1f7a; 1 }
        0x1feb => { out[0] = 0x1f7b; 1 }
        0x1fec => { out[0] = 0x1fe5; 1 }
        0x1ff2 => { out[0] = 0x1f7c; out[1] = 0x3b9; 2 }
        0x1ff3 => { out[0] = 0x3c9; out[1] = 0x3b9; 2 }
        0x1ff4 => { out[0] = 0x3ce; out[1] = 0x3b9; 2 }
        0x1ff6 => { out[0] = 0x3c9; out[1] = 0x342; 2 }
        0x1ff7 => { out[0] = 0x3c9; out[1] = 0x342; out[2] = 0x3b9; 3 }
        0x1ff8 => { out[0] = 0x1f78; 1 }
        0x1ff9 => { out[0] = 0x1f79; 1 }
        0x1ffa => { out[0] = 0x1f7c; 1 }
        0x1ffb => { out[0] = 0x1f7d; 1 }
        0x1ffc => { out[0] = 0x3c9; out[1] = 0x3b9; 2 }
        0x2126 => { out[0] = 0x3c9; 1 }
        0x212a => { out[0] = 0x6b; 1 }
        0x212b => { out[0] = 0xe5; 1 }
        0x2132 => { out[0] = 0x214e; 1 }
        0x2160 => { out[0] = 0x2170; 1 }
        0x2161 => { out[0] = 0x2171; 1 }
        0x2162 => { out[0] = 0x2172; 1 }
        0x2163 => { out[0] = 0x2173; 1 }
        0x2164 => { out[0] = 0x2174; 1 }
        0x2165 => { out[0] = 0x2175; 1 }
        0x2166 => { out[0] = 0x2176; 1 }
        0x2167 => { out[0] = 0x2177; 1 }
        0x2168 => { out[0] = 0x2178; 1 }
        0x2169 => { out[0] = 0x2179; 1 }
        0x216a => { out[0] = 0x217a; 1 }
        0x216b => { out[0] = 0x217b; 1 }
        0x216c => { out[0] = 0x217c; 1 }
        0x216d => { out[0] = 0x217d; 1 }
        0x216e => { out[0] = 0x217e; 1 }
        0x216f => { out[0] = 0x217f; 1 }
        0x2183 => { out[0] = 0x2184; 1 }
        0x24b6 => { out[0] = 0x24d0; 1 }
        0x24b7 => { out[0] = 0x24d1; 1 }
        0x24b8 => { out[0] = 0x24d2; 1 }
        0x24b9 => { out[0] = 0x24d3; 1 }
        0x24ba => { out[0] = 0x24d4; 1 }
        0x24bb => { out[0] = 0x24d5; 1 }
        0x24bc => { out[0] = 0x24d6; 1 }
        0x24bd => { out[0] = 0x24d7; 1 }
        0x24be => { out[0] = 0x24d8; 1 }
        0x24bf => { out[0] = 0x24d9; 1 }
        0x24c0 => { out[0] = 0x24da; 1 }
        0x24c1 => { out[0] = 0x24db; 1 }
        0x24c2 => { out[0] = 0x24dc; 1 }
        0x24c3 => { out[0] = 0x24dd; 1 }
        0x24c4 => { out[0] = 0x24de; 1 }
        0x24c5 => { out[0] = 0x24df; 1 }
        0x24c6 => { out[0] = 0x24e0; 1 }
        0x24c7 => { out[0] = 0x24e1; 1 }
        0x24c8 => { out[0] = 0x24e2; 1 }
        0x24c9 => { out[0] = 0x24e3; 1 }
        0x24ca => { out[0] = 0x24e4; 1 }
        0x24cb => { out[0] = 0x24e5; 1 }
        0x24cc => { out[0] = 0x24e6; 1 }
        0x24cd => { out[0] = 0x24e7; 1 }
        0x24ce => { out[0] = 0x24e8; 1 }
        0x24cf => { out[0] = 0x24e9; 1 }
        0x2c00 => { out[0] = 0x2c30; 1 }
        0x2c01 => { out[0] = 0x2c31; 1 }
        0x2c02 => { out[0] = 0x2c32; 1 }
        0x2c03 => { out[0] = 0x2c33; 1 }
        0x2c04 => { out[0] = 0x2c34; 1 }
        0x2c05 => { out[0] = 0x2c35; 1 }
        0x2c06 => { out[0] = 0x2c36; 1 }
        0x2c07 => { out[0] = 0x2c37; 1 }
        0x2c08 => { out[0] = 0x2c38; 1 }
        0x2c09 => { out[0] = 0x2c39; 1 }
        0x2c0a => { out[0] = 0x2c3a; 1 }
        0x2c0b => { out[0] = 0x2c3b; 1 }
        0x2c0c => { out[0] = 0x2c3c; 1 }
        0x2c0d => { out[0] = 0x2c3d; 1 }
        0x2c0e => { out[0] = 0x2c3e; 1 }
        0x2c0f => { out[0] = 0x2c3f; 1 }
        0x2c10 => { out[0] = 0x2c40; 1 }
        0x2c11 => { out[0] = 0x2c41; 1 }
        0x2c12 => { out[0] = 0x2c42; 1 }
        0x2c13 => { out[0] = 0x2c43; 1 }
        0x2c14 => { out[0] = 0x2c44; 1 }
        0x2c15 => { out[0] = 0x2c45; 1 }
        0x2c16 => { out[0] = 0x2c46; 1 }
        0x2c17 => { out[0] = 0x2c47; 1 }
        0x2c18 => { out[0] = 0x2c48; 1 }
        0x2c19 => { out[0] = 0x2c49; 1 }
        0x2c1a => { out[0] = 0x2c4a; 1 }
        0x2c1b => { out[0] = 0x2c4b; 1 }
        0x2c1c => { out[0] = 0x2c4c; 1 }
        0x2c1d => { out[0] = 0x2c4d; 1 }
        0x2c1e => { out[0] = 0x2c4e; 1 }
        0x2c1f => { out[0] = 0x2c4f; 1 }
        0x2c20 => { out[0] = 0x2c50; 1 }
        0x2c21 => { out[0] = 0x2c51; 1 }
        0x2c22 => { out[0] = 0x2c52; 1 }
        0x2c23 => { out[0] = 0x2c53; 1 }
        0x2c24 => { out[0] = 0x2c54; 1 }
        0x2c25 => { out[0] = 0x2c55; 1 }
        0x2c26 => { out[0] = 0x2c56; 1 }
        0x2c27 => { out[0] = 0x2c57; 1 }
        0x2c28 => { out[0] = 0x2c58; 1 }
        0x2c29 => { out[0] = 0x2c59; 1 }
        0x2c2a => { out[0] = 0x2c5a; 1 }
        0x2c2b => { out[0] = 0x2c5b; 1 }
        0x2c2c => { out[0] = 0x2c5c; 1 }
        0x2c2d => { out[0] = 0x2c5d; 1 }
        0x2c2e => { out[0] = 0x2c5e; 1 }
        0x2c60 => { out[0] = 0x2c61; 1 }
        0x2c62 => { out[0] = 0x26b; 1 }
        0x2c63 => { out[0] = 0x1d7d; 1 }
        0x2c64 => { out[0] = 0x27d; 1 }
        0x2c67 => { out[0] = 0x2c68; 1 }
        0x2c69 => { out[0] = 0x2c6a; 1 }
        0x2c6b => { out[0] = 0x2c6c; 1 }
        0x2c6d => { out[0] = 0x251; 1 }
        0x2c6e => { out[0] = 0x271; 1 }
        0x2c6f => { out[0] = 0x250; 1 }
        0x2c70 => { out[0] = 0x252; 1 }
        0x2c72 => { out[0] = 0x2c73; 1 }
        0x2c75 => { out[0] = 0x2c76; 1 }
        0x2c7e => { out[0] = 0x23f; 1 }
        0x2c7f => { out[0] = 0x240; 1 }
        0x2c80 => { out[0] = 0x2c81; 1 }
        0x2c82 => { out[0] = 0x2c83; 1 }
        0x2c84 => { out[0] = 0x2c85; 1 }
        0x2c86 => { out[0] = 0x2c87; 1 }
        0x2c88 => { out[0] = 0x2c89; 1 }
        0x2c8a => { out[0] = 0x2c8b; 1 }
        0x2c8c => { out[0] = 0x2c8d; 1 }
        0x2c8e => { out[0] = 0x2c8f; 1 }
        0x2c90 => { out[0] = 0x2c91; 1 }
        0x2c92 => { out[0] = 0x2c93; 1 }
        0x2c94 => { out[0] = 0x2c95; 1 }
        0x2c96 => { out[0] = 0x2c97; 1 }
        0x2c98 => { out[0] = 0x2c99; 1 }
        0x2c9a => { out[0] = 0x2c9b; 1 }
        0x2c9c => { out[0] = 0x2c9d; 1 }
        0x2c9e => { out[0] = 0x2c9f; 1 }
        0x2ca0 => { out[0] = 0x2ca1; 1 }
        0x2ca2 => { out[0] = 0x2ca3; 1 }
        0x2ca4 => { out[0] = 0x2ca5; 1 }
        0x2ca6 => { out[0] = 0x2ca7; 1 }
        0x2ca8 => { out[0] = 0x2ca9; 1 }
        0x2caa => { out[0] = 0x2cab; 1 }
        0x2cac => { out[0] = 0x2cad; 1 }
        0x2cae => { out[0] = 0x2caf; 1 }
        0x2cb0 => { out[0] = 0x2cb1; 1 }
        0x2cb2 => { out[0] = 0x2cb3; 1 }
        0x2cb4 => { out[0] = 0x2cb5; 1 }
        0x2cb6 => { out[0] = 0x2cb7; 1 }
        0x2cb8 => { out[0] = 0x2cb9; 1 }
        0x2cba => { out[0] = 0x2cbb; 1 }
        0x2cbc => { out[0] = 0x2cbd; 1 }
        0x2cbe => { out[0] = 0x2cbf; 1 }
        0x2cc0 => { out[0] = 0x2cc1; 1 }
        0x2cc2 => { out[0] = 0x2cc3; 1 }
        0x2cc4 => { out[0] = 0x2cc5; 1 }
        0x2cc6 => { out[0] = 0x2cc7; 1 }
        0x2cc8 => { out[0] = 0x2cc9; 1 }
        0x2cca => { out[0] = 0x2ccb; 1 }
        0x2ccc => { out[0] = 0x2ccd; 1 }
        0x2cce => { out[0] = 0x2ccf; 1 }
        0x2cd0 => { out[0] = 0x2cd1; 1 }
        0x2cd2 => { out[0] = 0x2cd3; 1 }
        0x2cd4 => { out[0] = 0x2cd5; 1 }
        0x2cd6 => { out[0] = 0x2cd7; 1 }
        0x2cd8 => { out[0] = 0x2cd9; 1 }
        0x2cda => { out[0] = 0x2cdb; 1 }
        0x2cdc => { out[0] = 0x2cdd; 1 }
        0x2cde => { out[0] = 0x2cdf; 1 }
        0x2ce0 => { out[0] = 0x2ce1; 1 }
        0x2ce2 => { out[0] = 0x2ce3; 1 }
        0x2ceb => { out[0] = 0x2cec; 1 }
        0x2ced => { out[0] = 0x2cee; 1 }
        0xa640 => { out[0] = 0xa641; 1 }
        0xa642 => { out[0] = 0xa643; 1 }
        0xa644 => { out[0] = 0xa645; 1 }
        0xa646 => { out[0] = 0xa647; 1 }
        0xa648 => { out[0] = 0xa649; 1 }
        0xa64a => { out[0] = 0xa64b; 1 }
        0xa64c => { out[0] = 0xa64d; 1 }
        0xa64e => { out[0] = 0xa64f; 1 }
        0xa650 => { out[0] = 0xa651; 1 }
        0xa652 => { out[0] = 0xa653; 1 }
        0xa654 => { out[0] = 0xa655; 1 }
        0xa656 => { out[0] = 0xa657; 1 }
        0xa658 => { out[0] = 0xa659; 1 }
        0xa65a => { out[0] = 0xa65b; 1 }
        0xa65c => { out[0] = 0xa65d; 1 }
        0xa65e => { out[0] = 0xa65f; 1 }
        0xa662 => { out[0] = 0xa663; 1 }
        0xa664 => { out[0] = 0xa665; 1 }
        0xa666 => { out[0] = 0xa667; 1 }
        0xa668 => { out[0] = 0xa669; 1 }
        0xa66a => { out[0] = 0xa66b; 1 }
        0xa66c => { out[0] = 0xa66d; 1 }
        0xa680 => { out[0] = 0xa681; 1 }
        0xa682 => { out[0] = 0xa683; 1 }
        0xa684 => { out[0] = 0xa685; 1 }
        0xa686 => { out[0] = 0xa687; 1 }
        0xa688 => { out[0] = 0xa689; 1 }
        0xa68a => { out[0] = 0xa68b; 1 }
        0xa68c => { out[0] = 0xa68d; 1 }
        0xa68e => { out[0] = 0xa68f; 1 }
        0xa690 => { out[0] = 0xa691; 1 }
        0xa692 => { out[0] = 0xa693; 1 }
        0xa694 => { out[0] = 0xa695; 1 }
        0xa696 => { out[0] = 0xa697; 1 }
        0xa722 => { out[0] = 0xa723; 1 }
        0xa724 => { out[0] = 0xa725; 1 }
        0xa726 => { out[0] = 0xa727; 1 }
        0xa728 => { out[0] = 0xa729; 1 }
        0xa72a => { out[0] = 0xa72b; 1 }
        0xa72c => { out[0] = 0xa72d; 1 }
        0xa72e => { out[0] = 0xa72f; 1 }
        0xa732 => { out[0] = 0xa733; 1 }
        0xa734 => { out[0] = 0xa735; 1 }
        0xa736 => { out[0] = 0xa737; 1 }
        0xa738 => { out[0] = 0xa739; 1 }
        0xa73a => { out[0] = 0xa73b; 1 }
        0xa73c => { out[0] = 0xa73d; 1 }
        0xa73e => { out[0] = 0xa73f; 1 }
        0xa740 => { out[0] = 0xa741; 1 }
        0xa742 => { out[0] = 0xa743; 1 }
        0xa744 => { out[0] = 0xa745; 1 }
        0xa746 => { out[0] = 0xa747; 1 }
        0xa748 => { out[0] = 0xa749; 1 }
        0xa74a => { out[0] = 0xa74b; 1 }
        0xa74c => { out[0] = 0xa74d; 1 }
        0xa74e => { out[0] = 0xa74f; 1 }
        0xa750 => { out[0] = 0xa751; 1 }
        0xa752 => { out[0] = 0xa753; 1 }
        0xa754 => { out[0] = 0xa755; 1 }
        0xa756 => { out[0] = 0xa757; 1 }
        0xa758 => { out[0] = 0xa759; 1 }
        0xa75a => { out[0] = 0xa75b; 1 }
        0xa75c => { out[0] = 0xa75d; 1 }
        0xa75e => { out[0] = 0xa75f; 1 }
        0xa760 => { out[0] = 0xa761; 1 }
        0xa762 => { out[0] = 0xa763; 1 }
        0xa764 => { out[0] = 0xa765; 1 }
        0xa766 => { out[0] = 0xa767; 1 }
        0xa768 => { out[0] = 0xa769; 1 }
        0xa76a => { out[0] = 0xa76b; 1 }
        0xa76c => { out[0] = 0xa76d; 1 }
        0xa76e => { out[0] = 0xa76f; 1 }
        0xa779 => { out[0] = 0xa77a; 1 }
        0xa77b => { out[0] = 0xa77c; 1 }
        0xa77d => { out[0] = 0x1d79; 1 }
        0xa77e => { out[0] = 0xa77f; 1 }
        0xa780 => { out[0] = 0xa781; 1 }
        0xa782 => { out[0] = 0xa783; 1 }
        0xa784 => { out[0] = 0xa785; 1 }
        0xa786 => { out[0] = 0xa787; 1 }
        0xa78b => { out[0] = 0xa78c; 1 }
        0xfb00 => { out[0] = 0x66; out[1] = 0x66; 2 }
        0xfb01 => { out[0] = 0x66; out[1] = 0x69; 2 }
        0xfb02 => { out[0] = 0x66; out[1] = 0x6c; 2 }
        0xfb03 => { out[0] = 0x66; out[1] = 0x66; out[2] = 0x69; 3 }
        0xfb04 => { out[0] = 0x66; out[1] = 0x66; out[2] = 0x6c; 3 }
        0xfb05 => { out[0] = 0x73; out[1] = 0x74; 2 }
        0xfb06 => { out[0] = 0x73; out[1] = 0x74; 2 }
        0xfb13 => { out[0] = 0x574; out[1] = 0x576; 2 }
        0xfb14 => { out[0] = 0x574; out[1] = 0x565; 2 }
        0xfb15 => { out[0] = 0x574; out[1] = 0x56b; 2 }
        0xfb16 => { out[0] = 0x57e; out[1] = 0x576; 2 }
        0xfb17 => { out[0] = 0x574; out[1] = 0x56d; 2 }
        0xff21 => { out[0] = 0xff41; 1 }
        0xff22 => { out[0] = 0xff42; 1 }
        0xff23 => { out[0] = 0xff43; 1 }
        0xff24 => { out[0] = 0xff44; 1 }
        0xff25 => { out[0] = 0xff45; 1 }
        0xff26 => { out[0] = 0xff46; 1 }
        0xff27 => { out[0] = 0xff47; 1 }
        0xff28 => { out[0] = 0xff48; 1 }
        0xff29 => { out[0] = 0xff49; 1 }
        0xff2a => { out[0] = 0xff4a; 1 }
        0xff2b => { out[0] = 0xff4b; 1 }
        0xff2c => { out[0] = 0xff4c; 1 }
        0xff2d => { out[0] = 0xff4d; 1 }
        0xff2e => { out[0] = 0xff4e; 1 }
        0xff2f => { out[0] = 0xff4f; 1 }
        0xff30 => { out[0] = 0xff50; 1 }
        0xff31 => { out[0] = 0xff51; 1 }
        0xff32 => { out[0] = 0xff52; 1 }
        0xff33 => { out[0] = 0xff53; 1 }
        0xff34 => { out[0] = 0xff54; 1 }
        0xff35 => { out[0] = 0xff55; 1 }
        0xff36 => { out[0] = 0xff56; 1 }
        0xff37 => { out[0] = 0xff57; 1 }
        0xff38 => { out[0] = 0xff58; 1 }
        0xff39 => { out[0] = 0xff59; 1 }
        0xff3a => { out[0] = 0xff5a; 1 }
        0x10400 => { out[0] = 0x10428; 1 }
        0x10401 => { out[0] = 0x10429; 1 }
        0x10402 => { out[0] = 0x1042a; 1 }
        0x10403 => { out[0] = 0x1042b; 1 }
        0x10404 => { out[0] = 0x1042c; 1 }
        0x10405 => { out[0] = 0x1042d; 1 }
        0x10406 => { out[0] = 0x1042e; 1 }
        0x10407 => { out[0] = 0x1042f; 1 }
        0x10408 => { out[0] = 0x10430; 1 }
        0x10409 => { out[0] = 0x10431; 1 }
        0x1040a => { out[0] = 0x10432; 1 }
        0x1040b => { out[0] = 0x10433; 1 }
        0x1040c => { out[0] = 0x10434; 1 }
        0x1040d => { out[0] = 0x10435; 1 }
        0x1040e => { out[0] = 0x10436; 1 }
        0x1040f => { out[0] = 0x10437; 1 }
        0x10410 => { out[0] = 0x10438; 1 }
        0x10411 => { out[0] = 0x10439; 1 }
        0x10412 => { out[0] = 0x1043a; 1 }
        0x10413 => { out[0] = 0x1043b; 1 }
        0x10414 => { out[0] = 0x1043c; 1 }
        0x10415 => { out[0] = 0x1043d; 1 }
        0x10416 => { out[0] = 0x1043e; 1 }
        0x10417 => { out[0] = 0x1043f; 1 }
        0x10418 => { out[0] = 0x10440; 1 }
        0x10419 => { out[0] = 0x10441; 1 }
        0x1041a => { out[0] = 0x10442; 1 }
        0x1041b => { out[0] = 0x10443; 1 }
        0x1041c => { out[0] = 0x10444; 1 }
        0x1041d => { out[0] = 0x10445; 1 }
        0x1041e => { out[0] = 0x10446; 1 }
        0x1041f => { out[0] = 0x10447; 1 }
        0x10420 => { out[0] = 0x10448; 1 }
        0x10421 => { out[0] = 0x10449; 1 }
        0x10422 => { out[0] = 0x1044a; 1 }
        0x10423 => { out[0] = 0x1044b; 1 }
        0x10424 => { out[0] = 0x1044c; 1 }
        0x10425 => { out[0] = 0x1044d; 1 }
        0x10426 => { out[0] = 0x1044e; 1 }
        0x10427 => { out[0] = 0x1044f; 1 }
        _ => { out[0] = input; 1 }
    }
}

/// Simple case folding (single codepoint, or itself).
pub fn fold_case_simple(input: u32) -> u32 {
    match input {
        0x41 => 0x61,
        0x42 => 0x62,
        0x43 => 0x63,
        0x44 => 0x64,
        0x45 => 0x65,
        0x46 => 0x66,
        0x47 => 0x67,
        0x48 => 0x68,
        0x49 => 0x69,
        0x4a => 0x6a,
        0x4b => 0x6b,
        0x4c => 0x6c,
        0x4d => 0x6d,
        0x4e => 0x6e,
        0x4f => 0x6f,
        0x50 => 0x70,
        0x51 => 0x71,
        0x52 => 0x72,
        0x53 => 0x73,
        0x54 => 0x74,
        0x55 => 0x75,
        0x56 => 0x76,
        0x57 => 0x77,
        0x58 => 0x78,
        0x59 => 0x79,
        0x5a => 0x7a,
        0xb5 => 0x3bc,
        0xc0 => 0xe0,
        0xc1 => 0xe1,
        0xc2 => 0xe2,
        0xc3 => 0xe3,
        0xc4 => 0xe4,
        0xc5 => 0xe5,
        0xc6 => 0xe6,
        0xc7 => 0xe7,
        0xc8 => 0xe8,
        0xc9 => 0xe9,
        0xca => 0xea,
        0xcb => 0xeb,
        0xcc => 0xec,
        0xcd => 0xed,
        0xce => 0xee,
        0xcf => 0xef,
        0xd0 => 0xf0,
        0xd1 => 0xf1,
        0xd2 => 0xf2,
        0xd3 => 0xf3,
        0xd4 => 0xf4,
        0xd5 => 0xf5,
        0xd6 => 0xf6,
        0xd8 => 0xf8,
        0xd9 => 0xf9,
        0xda => 0xfa,
        0xdb => 0xfb,
        0xdc => 0xfc,
        0xdd => 0xfd,
        0xde => 0xfe,
        0x100 => 0x101,
        0x102 => 0x103,
        0x104 => 0x105,
        0x106 => 0x107,
        0x108 => 0x109,
        0x10a => 0x10b,
        0x10c => 0x10d,
        0x10e => 0x10f,
        0x110 => 0x111,
        0x112 => 0x113,
        0x114 => 0x115,
        0x116 => 0x117,
        0x118 => 0x119,
        0x11a => 0x11b,
        0x11c => 0x11d,
        0x11e => 0x11f,
        0x120 => 0x121,
        0x122 => 0x123,
        0x124 => 0x125,
        0x126 => 0x127,
        0x128 => 0x129,
        0x12a => 0x12b,
        0x12c => 0x12d,
        0x12e => 0x12f,
        0x132 => 0x133,
        0x134 => 0x135,
        0x136 => 0x137,
        0x139 => 0x13a,
        0x13b => 0x13c,
        0x13d => 0x13e,
        0x13f => 0x140,
        0x141 => 0x142,
        0x143 => 0x144,
        0x145 => 0x146,
        0x147 => 0x148,
        0x14a => 0x14b,
        0x14c => 0x14d,
        0x14e => 0x14f,
        0x150 => 0x151,
        0x152 => 0x153,
        0x154 => 0x155,
        0x156 => 0x157,
        0x158 => 0x159,
        0x15a => 0x15b,
        0x15c => 0x15d,
        0x15e => 0x15f,
        0x160 => 0x161,
        0x162 => 0x163,
        0x164 => 0x165,
        0x166 => 0x167,
        0x168 => 0x169,
        0x16a => 0x16b,
        0x16c => 0x16d,
        0x16e => 0x16f,
        0x170 => 0x171,
        0x172 => 0x173,
        0x174 => 0x175,
        0x176 => 0x177,
        0x178 => 0xff,
        0x179 => 0x17a,
        0x17b => 0x17c,
        0x17d => 0x17e,
        0x17f => 0x73,
        0x181 => 0x253,
        0x182 => 0x183,
        0x184 => 0x185,
        0x186 => 0x254,
        0x187 => 0x188,
        0x189 => 0x256,
        0x18a => 0x257,
        0x18b => 0x18c,
        0x18e => 0x1dd,
        0x18f => 0x259,
        0x190 => 0x25b,
        0x191 => 0x192,
        0x193 => 0x260,
        0x194 => 0x263,
        0x196 => 0x269,
        0x197 => 0x268,
        0x198 => 0x199,
        0x19c => 0x26f,
        0x19d => 0x272,
        0x19f => 0x275,
        0x1a0 => 0x1a1,
        0x1a2 => 0x1a3,
        0x1a4 => 0x1a5,
        0x1a6 => 0x280,
        0x1a7 => 0x1a8,
        0x1a9 => 0x283,
        0x1ac => 0x1ad,
        0x1ae => 0x288,
        0x1af => 0x1b0,
        0x1b1 => 0x28a,
        0x1b2 => 0x28b,
        0x1b3 => 0x1b4,
        0x1b5 => 0x1b6,
        0x1b7 => 0x292,
        0x1b8 => 0x1b9,
        0x1bc => 0x1bd,
        0x1c4 => 0x1c6,
        0x1c5 => 0x1c6,
        0x1c7 => 0x1c9,
        0x1c8 => 0x1c9,
        0x1ca => 0x1cc,
        0x1cb => 0x1cc,
        0x1cd => 0x1ce,
        0x1cf => 0x1d0,
        0x1d1 => 0x1d2,
        0x1d3 => 0x1d4,
        0x1d5 => 0x1d6,
        0x1d7 => 0x1d8,
        0x1d9 => 0x1da,
        0x1db => 0x1dc,
        0x1de => 0x1df,
        0x1e0 => 0x1e1,
        0x1e2 => 0x1e3,
        0x1e4 => 0x1e5,
        0x1e6 => 0x1e7,
        0x1e8 => 0x1e9,
        0x1ea => 0x1eb,
        0x1ec => 0x1ed,
        0x1ee => 0x1ef,
        0x1f1 => 0x1f3,
        0x1f2 => 0x1f3,
        0x1f4 => 0x1f5,
        0x1f6 => 0x195,
        0x1f7 => 0x1bf,
        0x1f8 => 0x1f9,
        0x1fa => 0x1fb,
        0x1fc => 0x1fd,
        0x1fe => 0x1ff,
        0x200 => 0x201,
        0x202 => 0x203,
        0x204 => 0x205,
        0x206 => 0x207,
        0x208 => 0x209,
        0x20a => 0x20b,
        0x20c => 0x20d,
        0x20e => 0x20f,
        0x210 => 0x211,
        0x212 => 0x213,
        0x214 => 0x215,
        0x216 => 0x217,
        0x218 => 0x219,
        0x21a => 0x21b,
        0x21c => 0x21d,
        0x21e => 0x21f,
        0x220 => 0x19e,
        0x222 => 0x223,
        0x224 => 0x225,
        0x226 => 0x227,
        0x228 => 0x229,
        0x22a => 0x22b,
        0x22c => 0x22d,
        0x22e => 0x22f,
        0x230 => 0x231,
        0x232 => 0x233,
        0x23a => 0x2c65,
        0x23b => 0x23c,
        0x23d => 0x19a,
        0x23e => 0x2c66,
        0x241 => 0x242,
        0x243 => 0x180,
        0x244 => 0x289,
        0x245 => 0x28c,
        0x246 => 0x247,
        0x248 => 0x249,
        0x24a => 0x24b,
        0x24c => 0x24d,
        0x24e => 0x24f,
        0x345 => 0x3b9,
        0x370 => 0x371,
        0x372 => 0x373,
        0x376 => 0x377,
        0x386 => 0x3ac,
        0x388 => 0x3ad,
        0x389 => 0x3ae,
        0x38a => 0x3af,
        0x38c => 0x3cc,
        0x38e => 0x3cd,
        0x38f => 0x3ce,
        0x391 => 0x3b1,
        0x392 => 0x3b2,
        0x393 => 0x3b3,
        0x394 => 0x3b4,
        0x395 => 0x3b5,
        0x396 => 0x3b6,
        0x397 => 0x3b7,
        0x398 => 0x3b8,
        0x399 => 0x3b9,
        0x39a => 0x3ba,
        0x39b => 0x3bb,
        0x39c => 0x3bc,
        0x39d => 0x3bd,
        0x39e => 0x3be,
        0x39f => 0x3bf,
        0x3a0 => 0x3c0,
        0x3a1 => 0x3c1,
        0x3a3 => 0x3c3,
        0x3a4 => 0x3c4,
        0x3a5 => 0x3c5,
        0x3a6 => 0x3c6,
        0x3a7 => 0x3c7,
        0x3a8 => 0x3c8,
        0x3a9 => 0x3c9,
        0x3aa => 0x3ca,
        0x3ab => 0x3cb,
        0x3c2 => 0x3c3,
        0x3cf => 0x3d7,
        0x3d0 => 0x3b2,
        0x3d1 => 0x3b8,
        0x3d5 => 0x3c6,
        0x3d6 => 0x3c0,
        0x3d8 => 0x3d9,
        0x3da => 0x3db,
        0x3dc => 0x3dd,
        0x3de => 0x3df,
        0x3e0 => 0x3e1,
        0x3e2 => 0x3e3,
        0x3e4 => 0x3e5,
        0x3e6 => 0x3e7,
        0x3e8 => 0x3e9,
        0x3ea => 0x3eb,
        0x3ec => 0x3ed,
        0x3ee => 0x3ef,
        0x3f0 => 0x3ba,
        0x3f1 => 0x3c1,
        0x3f4 => 0x3b8,
        0x3f5 => 0x3b5,
        0x3f7 => 0x3f8,
        0x3f9 => 0x3f2,
        0x3fa => 0x3fb,
        0x3fd => 0x37b,
        0x3fe => 0x37c,
        0x3ff => 0x37d,
        0x400 => 0x450,
        0x401 => 0x451,
        0x402 => 0x452,
        0x403 => 0x453,
        0x404 => 0x454,
        0x405 => 0x455,
        0x406 => 0x456,
        0x407 => 0x457,
        0x408 => 0x458,
        0x409 => 0x459,
        0x40a => 0x45a,
        0x40b => 0x45b,
        0x40c => 0x45c,
        0x40d => 0x45d,
        0x40e => 0x45e,
        0x40f => 0x45f,
        0x410 => 0x430,
        0x411 => 0x431,
        0x412 => 0x432,
        0x413 => 0x433,
        0x414 => 0x434,
        0x415 => 0x435,
        0x416 => 0x436,
        0x417 => 0x437,
        0x418 => 0x438,
        0x419 => 0x439,
        0x41a => 0x43a,
        0x41b => 0x43b,
        0x41c => 0x43c,
        0x41d => 0x43d,
        0x41e => 0x43e,
        0x41f => 0x43f,
        0x420 => 0x440,
        0x421 => 0x441,
        0x422 => 0x442,
        0x423 => 0x443,
        0x424 => 0x444,
        0x425 => 0x445,
        0x426 => 0x446,
        0x427 => 0x447,
        0x428 => 0x448,
        0x429 => 0x449,
        0x42a => 0x44a,
        0x42b => 0x44b,
        0x42c => 0x44c,
        0x42d => 0x44d,
        0x42e => 0x44e,
        0x42f => 0x44f,
        0x460 => 0x461,
        0x462 => 0x463,
        0x464 => 0x465,
        0x466 => 0x467,
        0x468 => 0x469,
        0x46a => 0x46b,
        0x46c => 0x46d,
        0x46e => 0x46f,
        0x470 => 0x471,
        0x472 => 0x473,
        0x474 => 0x475,
        0x476 => 0x477,
        0x478 => 0x479,
        0x47a => 0x47b,
        0x47c => 0x47d,
        0x47e => 0x47f,
        0x480 => 0x481,
        0x48a => 0x48b,
        0x48c => 0x48d,
        0x48e => 0x48f,
        0x490 => 0x491,
        0x492 => 0x493,
        0x494 => 0x495,
        0x496 => 0x497,
        0x498 => 0x499,
        0x49a => 0x49b,
        0x49c => 0x49d,
        0x49e => 0x49f,
        0x4a0 => 0x4a1,
        0x4a2 => 0x4a3,
        0x4a4 => 0x4a5,
        0x4a6 => 0x4a7,
        0x4a8 => 0x4a9,
        0x4aa => 0x4ab,
        0x4ac => 0x4ad,
        0x4ae => 0x4af,
        0x4b0 => 0x4b1,
        0x4b2 => 0x4b3,
        0x4b4 => 0x4b5,
        0x4b6 => 0x4b7,
        0x4b8 => 0x4b9,
        0x4ba => 0x4bb,
        0x4bc => 0x4bd,
        0x4be => 0x4bf,
        0x4c0 => 0x4cf,
        0x4c1 => 0x4c2,
        0x4c3 => 0x4c4,
        0x4c5 => 0x4c6,
        0x4c7 => 0x4c8,
        0x4c9 => 0x4ca,
        0x4cb => 0x4cc,
        0x4cd => 0x4ce,
        0x4d0 => 0x4d1,
        0x4d2 => 0x4d3,
        0x4d4 => 0x4d5,
        0x4d6 => 0x4d7,
        0x4d8 => 0x4d9,
        0x4da => 0x4db,
        0x4dc => 0x4dd,
        0x4de => 0x4df,
        0x4e0 => 0x4e1,
        0x4e2 => 0x4e3,
        0x4e4 => 0x4e5,
        0x4e6 => 0x4e7,
        0x4e8 => 0x4e9,
        0x4ea => 0x4eb,
        0x4ec => 0x4ed,
        0x4ee => 0x4ef,
        0x4f0 => 0x4f1,
        0x4f2 => 0x4f3,
        0x4f4 => 0x4f5,
        0x4f6 => 0x4f7,
        0x4f8 => 0x4f9,
        0x4fa => 0x4fb,
        0x4fc => 0x4fd,
        0x4fe => 0x4ff,
        0x500 => 0x501,
        0x502 => 0x503,
        0x504 => 0x505,
        0x506 => 0x507,
        0x508 => 0x509,
        0x50a => 0x50b,
        0x50c => 0x50d,
        0x50e => 0x50f,
        0x510 => 0x511,
        0x512 => 0x513,
        0x514 => 0x515,
        0x516 => 0x517,
        0x518 => 0x519,
        0x51a => 0x51b,
        0x51c => 0x51d,
        0x51e => 0x51f,
        0x520 => 0x521,
        0x522 => 0x523,
        0x524 => 0x525,
        0x531 => 0x561,
        0x532 => 0x562,
        0x533 => 0x563,
        0x534 => 0x564,
        0x535 => 0x565,
        0x536 => 0x566,
        0x537 => 0x567,
        0x538 => 0x568,
        0x539 => 0x569,
        0x53a => 0x56a,
        0x53b => 0x56b,
        0x53c => 0x56c,
        0x53d => 0x56d,
        0x53e => 0x56e,
        0x53f => 0x56f,
        0x540 => 0x570,
        0x541 => 0x571,
        0x542 => 0x572,
        0x543 => 0x573,
        0x544 => 0x574,
        0x545 => 0x575,
        0x546 => 0x576,
        0x547 => 0x577,
        0x548 => 0x578,
        0x549 => 0x579,
        0x54a => 0x57a,
        0x54b => 0x57b,
        0x54c => 0x57c,
        0x54d => 0x57d,
        0x54e => 0x57e,
        0x54f => 0x57f,
        0x550 => 0x580,
        0x551 => 0x581,
        0x552 => 0x582,
        0x553 => 0x583,
        0x554 => 0x584,
        0x555 => 0x585,
        0x556 => 0x586,
        0x10a0 => 0x2d00,
        0x10a1 => 0x2d01,
        0x10a2 => 0x2d02,
        0x10a3 => 0x2d03,
        0x10a4 => 0x2d04,
        0x10a5 => 0x2d05,
        0x10a6 => 0x2d06,
        0x10a7 => 0x2d07,
        0x10a8 => 0x2d08,
        0x10a9 => 0x2d09,
        0x10aa => 0x2d0a,
        0x10ab => 0x2d0b,
        0x10ac => 0x2d0c,
        0x10ad => 0x2d0d,
        0x10ae => 0x2d0e,
        0x10af => 0x2d0f,
        0x10b0 => 0x2d10,
        0x10b1 => 0x2d11,
        0x10b2 => 0x2d12,
        0x10b3 => 0x2d13,
        0x10b4 => 0x2d14,
        0x10b5 => 0x2d15,
        0x10b6 => 0x2d16,
        0x10b7 => 0x2d17,
        0x10b8 => 0x2d18,
        0x10b9 => 0x2d19,
        0x10ba => 0x2d1a,
        0x10bb => 0x2d1b,
        0x10bc => 0x2d1c,
        0x10bd => 0x2d1d,
        0x10be => 0x2d1e,
        0x10bf => 0x2d1f,
        0x10c0 => 0x2d20,
        0x10c1 => 0x2d21,
        0x10c2 => 0x2d22,
        0x10c3 => 0x2d23,
        0x10c4 => 0x2d24,
        0x10c5 => 0x2d25,
        0x1e00 => 0x1e01,
        0x1e02 => 0x1e03,
        0x1e04 => 0x1e05,
        0x1e06 => 0x1e07,
        0x1e08 => 0x1e09,
        0x1e0a => 0x1e0b,
        0x1e0c => 0x1e0d,
        0x1e0e => 0x1e0f,
        0x1e10 => 0x1e11,
        0x1e12 => 0x1e13,
        0x1e14 => 0x1e15,
        0x1e16 => 0x1e17,
        0x1e18 => 0x1e19,
        0x1e1a => 0x1e1b,
        0x1e1c => 0x1e1d,
        0x1e1e => 0x1e1f,
        0x1e20 => 0x1e21,
        0x1e22 => 0x1e23,
        0x1e24 => 0x1e25,
        0x1e26 => 0x1e27,
        0x1e28 => 0x1e29,
        0x1e2a => 0x1e2b,
        0x1e2c => 0x1e2d,
        0x1e2e => 0x1e2f,
        0x1e30 => 0x1e31,
        0x1e32 => 0x1e33,
        0x1e34 => 0x1e35,
        0x1e36 => 0x1e37,
        0x1e38 => 0x1e39,
        0x1e3a => 0x1e3b,
        0x1e3c => 0x1e3d,
        0x1e3e => 0x1e3f,
        0x1e40 => 0x1e41,
        0x1e42 => 0x1e43,
        0x1e44 => 0x1e45,
        0x1e46 => 0x1e47,
        0x1e48 => 0x1e49,
        0x1e4a => 0x1e4b,
        0x1e4c => 0x1e4d,
        0x1e4e => 0x1e4f,
        0x1e50 => 0x1e51,
        0x1e52 => 0x1e53,
        0x1e54 => 0x1e55,
        0x1e56 => 0x1e57,
        0x1e58 => 0x1e59,
        0x1e5a => 0x1e5b,
        0x1e5c => 0x1e5d,
        0x1e5e => 0x1e5f,
        0x1e60 => 0x1e61,
        0x1e62 => 0x1e63,
        0x1e64 => 0x1e65,
        0x1e66 => 0x1e67,
        0x1e68 => 0x1e69,
        0x1e6a => 0x1e6b,
        0x1e6c => 0x1e6d,
        0x1e6e => 0x1e6f,
        0x1e70 => 0x1e71,
        0x1e72 => 0x1e73,
        0x1e74 => 0x1e75,
        0x1e76 => 0x1e77,
        0x1e78 => 0x1e79,
        0x1e7a => 0x1e7b,
        0x1e7c => 0x1e7d,
        0x1e7e => 0x1e7f,
        0x1e80 => 0x1e81,
        0x1e82 => 0x1e83,
        0x1e84 => 0x1e85,
        0x1e86 => 0x1e87,
        0x1e88 => 0x1e89,
        0x1e8a => 0x1e8b,
        0x1e8c => 0x1e8d,
        0x1e8e => 0x1e8f,
        0x1e90 => 0x1e91,
        0x1e92 => 0x1e93,
        0x1e94 => 0x1e95,
        0x1e9b => 0x1e61,
        0x1e9e => 0xdf,
        0x1ea0 => 0x1ea1,
        0x1ea2 => 0x1ea3,
        0x1ea4 => 0x1ea5,
        0x1ea6 => 0x1ea7,
        0x1ea8 => 0x1ea9,
        0x1eaa => 0x1eab,
        0x1eac => 0x1ead,
        0x1eae => 0x1eaf,
        0x1eb0 => 0x1eb1,
        0x1eb2 => 0x1eb3,
        0x1eb4 => 0x1eb5,
        0x1eb6 => 0x1eb7,
        0x1eb8 => 0x1eb9,
        0x1eba => 0x1ebb,
        0x1ebc => 0x1ebd,
        0x1ebe => 0x1ebf,
        0x1ec0 => 0x1ec1,
        0x1ec2 => 0x1ec3,
        0x1ec4 => 0x1ec5,
        0x1ec6 => 0x1ec7,
        0x1ec8 => 0x1ec9,
        0x1eca => 0x1ecb,
        0x1ecc => 0x1ecd,
        0x1ece => 0x1ecf,
        0x1ed0 => 0x1ed1,
        0x1ed2 => 0x1ed3,
        0x1ed4 => 0x1ed5,
        0x1ed6 => 0x1ed7,
        0x1ed8 => 0x1ed9,
        0x1eda => 0x1edb,
        0x1edc => 0x1edd,
        0x1ede => 0x1edf,
        0x1ee0 => 0x1ee1,
        0x1ee2 => 0x1ee3,
        0x1ee4 => 0x1ee5,
        0x1ee6 => 0x1ee7,
        0x1ee8 => 0x1ee9,
        0x1eea => 0x1eeb,
        0x1eec => 0x1eed,
        0x1eee => 0x1eef,
        0x1ef0 => 0x1ef1,
        0x1ef2 => 0x1ef3,
        0x1ef4 => 0x1ef5,
        0x1ef6 => 0x1ef7,
        0x1ef8 => 0x1ef9,
        0x1efa => 0x1efb,
        0x1efc => 0x1efd,
        0x1efe => 0x1eff,
        0x1f08 => 0x1f00,
        0x1f09 => 0x1f01,
        0x1f0a => 0x1f02,
        0x1f0b => 0x1f03,
        0x1f0c => 0x1f04,
        0x1f0d => 0x1f05,
        0x1f0e => 0x1f06,
        0x1f0f => 0x1f07,
        0x1f18 => 0x1f10,
        0x1f19 => 0x1f11,
        0x1f1a => 0x1f12,
        0x1f1b => 0x1f13,
        0x1f1c => 0x1f14,
        0x1f1d => 0x1f15,
        0x1f28 => 0x1f20,
        0x1f29 => 0x1f21,
        0x1f2a => 0x1f22,
        0x1f2b => 0x1f23,
        0x1f2c => 0x1f24,
        0x1f2d => 0x1f25,
        0x1f2e => 0x1f26,
        0x1f2f => 0x1f27,
        0x1f38 => 0x1f30,
        0x1f39 => 0x1f31,
        0x1f3a => 0x1f32,
        0x1f3b => 0x1f33,
        0x1f3c => 0x1f34,
        0x1f3d => 0x1f35,
        0x1f3e => 0x1f36,
        0x1f3f => 0x1f37,
        0x1f48 => 0x1f40,
        0x1f49 => 0x1f41,
        0x1f4a => 0x1f42,
        0x1f4b => 0x1f43,
        0x1f4c => 0x1f44,
        0x1f4d => 0x1f45,
        0x1f59 => 0x1f51,
        0x1f5b => 0x1f53,
        0x1f5d => 0x1f55,
        0x1f5f => 0x1f57,
        0x1f68 => 0x1f60,
        0x1f69 => 0x1f61,
        0x1f6a => 0x1f62,
        0x1f6b => 0x1f63,
        0x1f6c => 0x1f64,
        0x1f6d => 0x1f65,
        0x1f6e => 0x1f66,
        0x1f6f => 0x1f67,
        0x1f88 => 0x1f80,
        0x1f89 => 0x1f81,
        0x1f8a => 0x1f82,
        0x1f8b => 0x1f83,
        0x1f8c => 0x1f84,
        0x1f8d => 0x1f85,
        0x1f8e => 0x1f86,
        0x1f8f => 0x1f87,
        0x1f98 => 0x1f90,
        0x1f99 => 0x1f91,
        0x1f9a => 0x1f92,
        0x1f9b => 0x1f93,
        0x1f9c => 0x1f94,
        0x1f9d => 0x1f95,
        0x1f9e => 0x1f96,
        0x1f9f => 0x1f97,
        0x1fa8 => 0x1fa0,
        0x1fa9 => 0x1fa1,
        0x1faa => 0x1fa2,
        0x1fab => 0x1fa3,
        0x1fac => 0x1fa4,
        0x1fad => 0x1fa5,
        0x1fae => 0x1fa6,
        0x1faf => 0x1fa7,
        0x1fb8 => 0x1fb0,
        0x1fb9 => 0x1fb1,
        0x1fba => 0x1f70,
        0x1fbb => 0x1f71,
        0x1fbc => 0x1fb3,
        0x1fbe => 0x3b9,
        0x1fc8 => 0x1f72,
        0x1fc9 => 0x1f73,
        0x1fca => 0x1f74,
        0x1fcb => 0x1f75,
        0x1fcc => 0x1fc3,
        0x1fd8 => 0x1fd0,
        0x1fd9 => 0x1fd1,
        0x1fda => 0x1f76,
        0x1fdb => 0x1f77,
        0x1fe8 => 0x1fe0,
        0x1fe9 => 0x1fe1,
        0x1fea => 0x1f7a,
        0x1feb => 0x1f7b,
        0x1fec => 0x1fe5,
        0x1ff8 => 0x1f78,
        0x1ff9 => 0x1f79,
        0x1ffa => 0x1f7c,
        0x1ffb => 0x1f7d,
        0x1ffc => 0x1ff3,
        0x2126 => 0x3c9,
        0x212a => 0x6b,
        0x212b => 0xe5,
        0x2132 => 0x214e,
        0x2160 => 0x2170,
        0x2161 => 0x2171,
        0x2162 => 0x2172,
        0x2163 => 0x2173,
        0x2164 => 0x2174,
        0x2165 => 0x2175,
        0x2166 => 0x2176,
        0x2167 => 0x2177,
        0x2168 => 0x2178,
        0x2169 => 0x2179,
        0x216a => 0x217a,
        0x216b => 0x217b,
        0x216c => 0x217c,
        0x216d => 0x217d,
        0x216e => 0x217e,
        0x216f => 0x217f,
        0x2183 => 0x2184,
        0x24b6 => 0x24d0,
        0x24b7 => 0x24d1,
        0x24b8 => 0x24d2,
        0x24b9 => 0x24d3,
        0x24ba => 0x24d4,
        0x24bb => 0x24d5,
        0x24bc => 0x24d6,
        0x24bd => 0x24d7,
        0x24be => 0x24d8,
        0x24bf => 0x24d9,
        0x24c0 => 0x24da,
        0x24c1 => 0x24db,
        0x24c2 => 0x24dc,
        0x24c3 => 0x24dd,
        0x24c4 => 0x24de,
        0x24c5 => 0x24df,
        0x24c6 => 0x24e0,
        0x24c7 => 0x24e1,
        0x24c8 => 0x24e2,
        0x24c9 => 0x24e3,
        0x24ca => 0x24e4,
        0x24cb => 0x24e5,
        0x24cc => 0x24e6,
        0x24cd => 0x24e7,
        0x24ce => 0x24e8,
        0x24cf => 0x24e9,
        0x2c00 => 0x2c30,
        0x2c01 => 0x2c31,
        0x2c02 => 0x2c32,
        0x2c03 => 0x2c33,
        0x2c04 => 0x2c34,
        0x2c05 => 0x2c35,
        0x2c06 => 0x2c36,
        0x2c07 => 0x2c37,
        0x2c08 => 0x2c38,
        0x2c09 => 0x2c39,
        0x2c0a => 0x2c3a,
        0x2c0b => 0x2c3b,
        0x2c0c => 0x2c3c,
        0x2c0d => 0x2c3d,
        0x2c0e => 0x2c3e,
        0x2c0f => 0x2c3f,
        0x2c10 => 0x2c40,
        0x2c11 => 0x2c41,
        0x2c12 => 0x2c42,
        0x2c13 => 0x2c43,
        0x2c14 => 0x2c44,
        0x2c15 => 0x2c45,
        0x2c16 => 0x2c46,
        0x2c17 => 0x2c47,
        0x2c18 => 0x2c48,
        0x2c19 => 0x2c49,
        0x2c1a => 0x2c4a,
        0x2c1b => 0x2c4b,
        0x2c1c => 0x2c4c,
        0x2c1d => 0x2c4d,
        0x2c1e => 0x2c4e,
        0x2c1f => 0x2c4f,
        0x2c20 => 0x2c50,
        0x2c21 => 0x2c51,
        0x2c22 => 0x2c52,
        0x2c23 => 0x2c53,
        0x2c24 => 0x2c54,
        0x2c25 => 0x2c55,
        0x2c26 => 0x2c56,
        0x2c27 => 0x2c57,
        0x2c28 => 0x2c58,
        0x2c29 => 0x2c59,
        0x2c2a => 0x2c5a,
        0x2c2b => 0x2c5b,
        0x2c2c => 0x2c5c,
        0x2c2d => 0x2c5d,
        0x2c2e => 0x2c5e,
        0x2c60 => 0x2c61,
        0x2c62 => 0x26b,
        0x2c63 => 0x1d7d,
        0x2c64 => 0x27d,
        0x2c67 => 0x2c68,
        0x2c69 => 0x2c6a,
        0x2c6b => 0x2c6c,
        0x2c6d => 0x251,
        0x2c6e => 0x271,
        0x2c6f => 0x250,
        0x2c70 => 0x252,
        0x2c72 => 0x2c73,
        0x2c75 => 0x2c76,
        0x2c7e => 0x23f,
        0x2c7f => 0x240,
        0x2c80 => 0x2c81,
        0x2c82 => 0x2c83,
        0x2c84 => 0x2c85,
        0x2c86 => 0x2c87,
        0x2c88 => 0x2c89,
        0x2c8a => 0x2c8b,
        0x2c8c => 0x2c8d,
        0x2c8e => 0x2c8f,
        0x2c90 => 0x2c91,
        0x2c92 => 0x2c93,
        0x2c94 => 0x2c95,
        0x2c96 => 0x2c97,
        0x2c98 => 0x2c99,
        0x2c9a => 0x2c9b,
        0x2c9c => 0x2c9d,
        0x2c9e => 0x2c9f,
        0x2ca0 => 0x2ca1,
        0x2ca2 => 0x2ca3,
        0x2ca4 => 0x2ca5,
        0x2ca6 => 0x2ca7,
        0x2ca8 => 0x2ca9,
        0x2caa => 0x2cab,
        0x2cac => 0x2cad,
        0x2cae => 0x2caf,
        0x2cb0 => 0x2cb1,
        0x2cb2 => 0x2cb3,
        0x2cb4 => 0x2cb5,
        0x2cb6 => 0x2cb7,
        0x2cb8 => 0x2cb9,
        0x2cba => 0x2cbb,
        0x2cbc => 0x2cbd,
        0x2cbe => 0x2cbf,
        0x2cc0 => 0x2cc1,
        0x2cc2 => 0x2cc3,
        0x2cc4 => 0x2cc5,
        0x2cc6 => 0x2cc7,
        0x2cc8 => 0x2cc9,
        0x2cca => 0x2ccb,
        0x2ccc => 0x2ccd,
        0x2cce => 0x2ccf,
        0x2cd0 => 0x2cd1,
        0x2cd2 => 0x2cd3,
        0x2cd4 => 0x2cd5,
        0x2cd6 => 0x2cd7,
        0x2cd8 => 0x2cd9,
        0x2cda => 0x2cdb,
        0x2cdc => 0x2cdd,
        0x2cde => 0x2cdf,
        0x2ce0 => 0x2ce1,
        0x2ce2 => 0x2ce3,
        0x2ceb => 0x2cec,
        0x2ced => 0x2cee,
        0xa640 => 0xa641,
        0xa642 => 0xa643,
        0xa644 => 0xa645,
        0xa646 => 0xa647,
        0xa648 => 0xa649,
        0xa64a => 0xa64b,
        0xa64c => 0xa64d,
        0xa64e => 0xa64f,
        0xa650 => 0xa651,
        0xa652 => 0xa653,
        0xa654 => 0xa655,
        0xa656 => 0xa657,
        0xa658 => 0xa659,
        0xa65a => 0xa65b,
        0xa65c => 0xa65d,
        0xa65e => 0xa65f,
        0xa662 => 0xa663,
        0xa664 => 0xa665,
        0xa666 => 0xa667,
        0xa668 => 0xa669,
        0xa66a => 0xa66b,
        0xa66c => 0xa66d,
        0xa680 => 0xa681,
        0xa682 => 0xa683,
        0xa684 => 0xa685,
        0xa686 => 0xa687,
        0xa688 => 0xa689,
        0xa68a => 0xa68b,
        0xa68c => 0xa68d,
        0xa68e => 0xa68f,
        0xa690 => 0xa691,
        0xa692 => 0xa693,
        0xa694 => 0xa695,
        0xa696 => 0xa697,
        0xa722 => 0xa723,
        0xa724 => 0xa725,
        0xa726 => 0xa727,
        0xa728 => 0xa729,
        0xa72a => 0xa72b,
        0xa72c => 0xa72d,
        0xa72e => 0xa72f,
        0xa732 => 0xa733,
        0xa734 => 0xa735,
        0xa736 => 0xa737,
        0xa738 => 0xa739,
        0xa73a => 0xa73b,
        0xa73c => 0xa73d,
        0xa73e => 0xa73f,
        0xa740 => 0xa741,
        0xa742 => 0xa743,
        0xa744 => 0xa745,
        0xa746 => 0xa747,
        0xa748 => 0xa749,
        0xa74a => 0xa74b,
        0xa74c => 0xa74d,
        0xa74e => 0xa74f,
        0xa750 => 0xa751,
        0xa752 => 0xa753,
        0xa754 => 0xa755,
        0xa756 => 0xa757,
        0xa758 => 0xa759,
        0xa75a => 0xa75b,
        0xa75c => 0xa75d,
        0xa75e => 0xa75f,
        0xa760 => 0xa761,
        0xa762 => 0xa763,
        0xa764 => 0xa765,
        0xa766 => 0xa767,
        0xa768 => 0xa769,
        0xa76a => 0xa76b,
        0xa76c => 0xa76d,
        0xa76e => 0xa76f,
        0xa779 => 0xa77a,
        0xa77b => 0xa77c,
        0xa77d => 0x1d79,
        0xa77e => 0xa77f,
        0xa780 => 0xa781,
        0xa782 => 0xa783,
        0xa784 => 0xa785,
        0xa786 => 0xa787,
        0xa78b => 0xa78c,
        0xff21 => 0xff41,
        0xff22 => 0xff42,
        0xff23 => 0xff43,
        0xff24 => 0xff44,
        0xff25 => 0xff45,
        0xff26 => 0xff46,
        0xff27 => 0xff47,
        0xff28 => 0xff48,
        0xff29 => 0xff49,
        0xff2a => 0xff4a,
        0xff2b => 0xff4b,
        0xff2c => 0xff4c,
        0xff2d => 0xff4d,
        0xff2e => 0xff4e,
        0xff2f => 0xff4f,
        0xff30 => 0xff50,
        0xff31 => 0xff51,
        0xff32 => 0xff52,
        0xff33 => 0xff53,
        0xff34 => 0xff54,
        0xff35 => 0xff55,
        0xff36 => 0xff56,
        0xff37 => 0xff57,
        0xff38 => 0xff58,
        0xff39 => 0xff59,
        0xff3a => 0xff5a,
        0x10400 => 0x10428,
        0x10401 => 0x10429,
        0x10402 => 0x1042a,
        0x10403 => 0x1042b,
        0x10404 => 0x1042c,
        0x10405 => 0x1042d,
        0x10406 => 0x1042e,
        0x10407 => 0x1042f,
        0x10408 => 0x10430,
        0x10409 => 0x10431,
        0x1040a => 0x10432,
        0x1040b => 0x10433,
        0x1040c => 0x10434,
        0x1040d => 0x10435,
        0x1040e => 0x10436,
        0x1040f => 0x10437,
        0x10410 => 0x10438,
        0x10411 => 0x10439,
        0x10412 => 0x1043a,
        0x10413 => 0x1043b,
        0x10414 => 0x1043c,
        0x10415 => 0x1043d,
        0x10416 => 0x1043e,
        0x10417 => 0x1043f,
        0x10418 => 0x10440,
        0x10419 => 0x10441,
        0x1041a => 0x10442,
        0x1041b => 0x10443,
        0x1041c => 0x10444,
        0x1041d => 0x10445,
        0x1041e => 0x10446,
        0x1041f => 0x10447,
        0x10420 => 0x10448,
        0x10421 => 0x10449,
        0x10422 => 0x1044a,
        0x10423 => 0x1044b,
        0x10424 => 0x1044c,
        0x10425 => 0x1044d,
        0x10426 => 0x1044e,
        0x10427 => 0x1044f,
        _ => input,
    }
}

/// Diacritic folding over a codepoint slice. Returns (folded cp, consumed).
/// Mirrors foldDiacritic() in the original C++.
pub fn fold_diacritic(input: &[u32]) -> (u32, usize) {
    if input.len() > 0 {
        match input.get(0) {
            Some(&0x41) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (65, 2);
                        }
                        Some(&0x301) => {
                            return (65, 2);
                        }
                        Some(&0x302) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (65, 3);
                                    }
                                    Some(&0x301) => {
                                        return (65, 3);
                                    }
                                    Some(&0x303) => {
                                        return (65, 3);
                                    }
                                    Some(&0x309) => {
                                        return (65, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (65, 2);
                        }
                        Some(&0x303) => {
                            return (65, 2);
                        }
                        Some(&0x304) => {
                            return (65, 2);
                        }
                        Some(&0x306) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (65, 3);
                                    }
                                    Some(&0x301) => {
                                        return (65, 3);
                                    }
                                    Some(&0x303) => {
                                        return (65, 3);
                                    }
                                    Some(&0x309) => {
                                        return (65, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (65, 2);
                        }
                        Some(&0x307) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (65, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (65, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (65, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (65, 2);
                        }
                        Some(&0x309) => {
                            return (65, 2);
                        }
                        Some(&0x30a) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (65, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (65, 2);
                        }
                        Some(&0x30c) => {
                            return (65, 2);
                        }
                        Some(&0x30f) => {
                            return (65, 2);
                        }
                        Some(&0x311) => {
                            return (65, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x302) => {
                                        return (65, 3);
                                    }
                                    Some(&0x306) => {
                                        return (65, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (65, 2);
                        }
                        Some(&0x325) => {
                            return (65, 2);
                        }
                        Some(&0x328) => {
                            return (65, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x42) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (66, 2);
                        }
                        Some(&0x323) => {
                            return (66, 2);
                        }
                        Some(&0x331) => {
                            return (66, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x43) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (67, 2);
                        }
                        Some(&0x302) => {
                            return (67, 2);
                        }
                        Some(&0x307) => {
                            return (67, 2);
                        }
                        Some(&0x30c) => {
                            return (67, 2);
                        }
                        Some(&0x327) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (67, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (67, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x44) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (68, 2);
                        }
                        Some(&0x30c) => {
                            return (68, 2);
                        }
                        Some(&0x323) => {
                            return (68, 2);
                        }
                        Some(&0x327) => {
                            return (68, 2);
                        }
                        Some(&0x32d) => {
                            return (68, 2);
                        }
                        Some(&0x331) => {
                            return (68, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x45) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (69, 2);
                        }
                        Some(&0x301) => {
                            return (69, 2);
                        }
                        Some(&0x302) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (69, 3);
                                    }
                                    Some(&0x301) => {
                                        return (69, 3);
                                    }
                                    Some(&0x303) => {
                                        return (69, 3);
                                    }
                                    Some(&0x309) => {
                                        return (69, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (69, 2);
                        }
                        Some(&0x303) => {
                            return (69, 2);
                        }
                        Some(&0x304) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (69, 3);
                                    }
                                    Some(&0x301) => {
                                        return (69, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (69, 2);
                        }
                        Some(&0x306) => {
                            return (69, 2);
                        }
                        Some(&0x307) => {
                            return (69, 2);
                        }
                        Some(&0x308) => {
                            return (69, 2);
                        }
                        Some(&0x309) => {
                            return (69, 2);
                        }
                        Some(&0x30c) => {
                            return (69, 2);
                        }
                        Some(&0x30f) => {
                            return (69, 2);
                        }
                        Some(&0x311) => {
                            return (69, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x302) => {
                                        return (69, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (69, 2);
                        }
                        Some(&0x327) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x306) => {
                                        return (69, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (69, 2);
                        }
                        Some(&0x328) => {
                            return (69, 2);
                        }
                        Some(&0x32d) => {
                            return (69, 2);
                        }
                        Some(&0x330) => {
                            return (69, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x46) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (70, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x47) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (71, 2);
                        }
                        Some(&0x302) => {
                            return (71, 2);
                        }
                        Some(&0x304) => {
                            return (71, 2);
                        }
                        Some(&0x306) => {
                            return (71, 2);
                        }
                        Some(&0x307) => {
                            return (71, 2);
                        }
                        Some(&0x30c) => {
                            return (71, 2);
                        }
                        Some(&0x327) => {
                            return (71, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x48) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x302) => {
                            return (72, 2);
                        }
                        Some(&0x307) => {
                            return (72, 2);
                        }
                        Some(&0x308) => {
                            return (72, 2);
                        }
                        Some(&0x30c) => {
                            return (72, 2);
                        }
                        Some(&0x323) => {
                            return (72, 2);
                        }
                        Some(&0x327) => {
                            return (72, 2);
                        }
                        Some(&0x32e) => {
                            return (72, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x49) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (73, 2);
                        }
                        Some(&0x301) => {
                            return (73, 2);
                        }
                        Some(&0x302) => {
                            return (73, 2);
                        }
                        Some(&0x303) => {
                            return (73, 2);
                        }
                        Some(&0x304) => {
                            return (73, 2);
                        }
                        Some(&0x306) => {
                            return (73, 2);
                        }
                        Some(&0x307) => {
                            return (73, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (73, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (73, 2);
                        }
                        Some(&0x309) => {
                            return (73, 2);
                        }
                        Some(&0x30c) => {
                            return (73, 2);
                        }
                        Some(&0x30f) => {
                            return (73, 2);
                        }
                        Some(&0x311) => {
                            return (73, 2);
                        }
                        Some(&0x323) => {
                            return (73, 2);
                        }
                        Some(&0x328) => {
                            return (73, 2);
                        }
                        Some(&0x330) => {
                            return (73, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4a) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x302) => {
                            return (74, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4b) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (75, 2);
                        }
                        Some(&0x30c) => {
                            return (75, 2);
                        }
                        Some(&0x323) => {
                            return (75, 2);
                        }
                        Some(&0x327) => {
                            return (75, 2);
                        }
                        Some(&0x331) => {
                            return (75, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4c) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (76, 2);
                        }
                        Some(&0x30c) => {
                            return (76, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (76, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (76, 2);
                        }
                        Some(&0x327) => {
                            return (76, 2);
                        }
                        Some(&0x32d) => {
                            return (76, 2);
                        }
                        Some(&0x331) => {
                            return (76, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4d) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (77, 2);
                        }
                        Some(&0x307) => {
                            return (77, 2);
                        }
                        Some(&0x323) => {
                            return (77, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4e) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (78, 2);
                        }
                        Some(&0x301) => {
                            return (78, 2);
                        }
                        Some(&0x303) => {
                            return (78, 2);
                        }
                        Some(&0x307) => {
                            return (78, 2);
                        }
                        Some(&0x30c) => {
                            return (78, 2);
                        }
                        Some(&0x323) => {
                            return (78, 2);
                        }
                        Some(&0x327) => {
                            return (78, 2);
                        }
                        Some(&0x32d) => {
                            return (78, 2);
                        }
                        Some(&0x331) => {
                            return (78, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4f) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (79, 2);
                        }
                        Some(&0x301) => {
                            return (79, 2);
                        }
                        Some(&0x302) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (79, 3);
                                    }
                                    Some(&0x301) => {
                                        return (79, 3);
                                    }
                                    Some(&0x303) => {
                                        return (79, 3);
                                    }
                                    Some(&0x309) => {
                                        return (79, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (79, 2);
                        }
                        Some(&0x303) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (79, 3);
                                    }
                                    Some(&0x304) => {
                                        return (79, 3);
                                    }
                                    Some(&0x308) => {
                                        return (79, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (79, 2);
                        }
                        Some(&0x304) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (79, 3);
                                    }
                                    Some(&0x301) => {
                                        return (79, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (79, 2);
                        }
                        Some(&0x306) => {
                            return (79, 2);
                        }
                        Some(&0x307) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (79, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (79, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (79, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (79, 2);
                        }
                        Some(&0x309) => {
                            return (79, 2);
                        }
                        Some(&0x30b) => {
                            return (79, 2);
                        }
                        Some(&0x30c) => {
                            return (79, 2);
                        }
                        Some(&0x30f) => {
                            return (79, 2);
                        }
                        Some(&0x311) => {
                            return (79, 2);
                        }
                        Some(&0x31b) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (79, 3);
                                    }
                                    Some(&0x301) => {
                                        return (79, 3);
                                    }
                                    Some(&0x303) => {
                                        return (79, 3);
                                    }
                                    Some(&0x309) => {
                                        return (79, 3);
                                    }
                                    Some(&0x323) => {
                                        return (79, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (79, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x302) => {
                                        return (79, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (79, 2);
                        }
                        Some(&0x328) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (79, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (79, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x50) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (80, 2);
                        }
                        Some(&0x307) => {
                            return (80, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x52) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (82, 2);
                        }
                        Some(&0x307) => {
                            return (82, 2);
                        }
                        Some(&0x30c) => {
                            return (82, 2);
                        }
                        Some(&0x30f) => {
                            return (82, 2);
                        }
                        Some(&0x311) => {
                            return (82, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (82, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (82, 2);
                        }
                        Some(&0x327) => {
                            return (82, 2);
                        }
                        Some(&0x331) => {
                            return (82, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x53) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x307) => {
                                        return (83, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (83, 2);
                        }
                        Some(&0x302) => {
                            return (83, 2);
                        }
                        Some(&0x307) => {
                            return (83, 2);
                        }
                        Some(&0x30c) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x307) => {
                                        return (83, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (83, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x307) => {
                                        return (83, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (83, 2);
                        }
                        Some(&0x326) => {
                            return (83, 2);
                        }
                        Some(&0x327) => {
                            return (83, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x54) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (84, 2);
                        }
                        Some(&0x30c) => {
                            return (84, 2);
                        }
                        Some(&0x323) => {
                            return (84, 2);
                        }
                        Some(&0x326) => {
                            return (84, 2);
                        }
                        Some(&0x327) => {
                            return (84, 2);
                        }
                        Some(&0x32d) => {
                            return (84, 2);
                        }
                        Some(&0x331) => {
                            return (84, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x55) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (85, 2);
                        }
                        Some(&0x301) => {
                            return (85, 2);
                        }
                        Some(&0x302) => {
                            return (85, 2);
                        }
                        Some(&0x303) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (85, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (85, 2);
                        }
                        Some(&0x304) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x308) => {
                                        return (85, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (85, 2);
                        }
                        Some(&0x306) => {
                            return (85, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (85, 3);
                                    }
                                    Some(&0x301) => {
                                        return (85, 3);
                                    }
                                    Some(&0x304) => {
                                        return (85, 3);
                                    }
                                    Some(&0x30c) => {
                                        return (85, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (85, 2);
                        }
                        Some(&0x309) => {
                            return (85, 2);
                        }
                        Some(&0x30a) => {
                            return (85, 2);
                        }
                        Some(&0x30b) => {
                            return (85, 2);
                        }
                        Some(&0x30c) => {
                            return (85, 2);
                        }
                        Some(&0x30f) => {
                            return (85, 2);
                        }
                        Some(&0x311) => {
                            return (85, 2);
                        }
                        Some(&0x31b) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (85, 3);
                                    }
                                    Some(&0x301) => {
                                        return (85, 3);
                                    }
                                    Some(&0x303) => {
                                        return (85, 3);
                                    }
                                    Some(&0x309) => {
                                        return (85, 3);
                                    }
                                    Some(&0x323) => {
                                        return (85, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (85, 2);
                        }
                        Some(&0x323) => {
                            return (85, 2);
                        }
                        Some(&0x324) => {
                            return (85, 2);
                        }
                        Some(&0x328) => {
                            return (85, 2);
                        }
                        Some(&0x32d) => {
                            return (85, 2);
                        }
                        Some(&0x330) => {
                            return (85, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x56) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x303) => {
                            return (86, 2);
                        }
                        Some(&0x323) => {
                            return (86, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x57) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (87, 2);
                        }
                        Some(&0x301) => {
                            return (87, 2);
                        }
                        Some(&0x302) => {
                            return (87, 2);
                        }
                        Some(&0x307) => {
                            return (87, 2);
                        }
                        Some(&0x308) => {
                            return (87, 2);
                        }
                        Some(&0x323) => {
                            return (87, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x58) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (88, 2);
                        }
                        Some(&0x308) => {
                            return (88, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x59) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (89, 2);
                        }
                        Some(&0x301) => {
                            return (89, 2);
                        }
                        Some(&0x302) => {
                            return (89, 2);
                        }
                        Some(&0x303) => {
                            return (89, 2);
                        }
                        Some(&0x304) => {
                            return (89, 2);
                        }
                        Some(&0x307) => {
                            return (89, 2);
                        }
                        Some(&0x308) => {
                            return (89, 2);
                        }
                        Some(&0x309) => {
                            return (89, 2);
                        }
                        Some(&0x323) => {
                            return (89, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5a) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (90, 2);
                        }
                        Some(&0x302) => {
                            return (90, 2);
                        }
                        Some(&0x307) => {
                            return (90, 2);
                        }
                        Some(&0x30c) => {
                            return (90, 2);
                        }
                        Some(&0x323) => {
                            return (90, 2);
                        }
                        Some(&0x331) => {
                            return (90, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x61) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (97, 2);
                        }
                        Some(&0x301) => {
                            return (97, 2);
                        }
                        Some(&0x302) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (97, 3);
                                    }
                                    Some(&0x301) => {
                                        return (97, 3);
                                    }
                                    Some(&0x303) => {
                                        return (97, 3);
                                    }
                                    Some(&0x309) => {
                                        return (97, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (97, 2);
                        }
                        Some(&0x303) => {
                            return (97, 2);
                        }
                        Some(&0x304) => {
                            return (97, 2);
                        }
                        Some(&0x306) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (97, 3);
                                    }
                                    Some(&0x301) => {
                                        return (97, 3);
                                    }
                                    Some(&0x303) => {
                                        return (97, 3);
                                    }
                                    Some(&0x309) => {
                                        return (97, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (97, 2);
                        }
                        Some(&0x307) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (97, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (97, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (97, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (97, 2);
                        }
                        Some(&0x309) => {
                            return (97, 2);
                        }
                        Some(&0x30a) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (97, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (97, 2);
                        }
                        Some(&0x30c) => {
                            return (97, 2);
                        }
                        Some(&0x30f) => {
                            return (97, 2);
                        }
                        Some(&0x311) => {
                            return (97, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x302) => {
                                        return (97, 3);
                                    }
                                    Some(&0x306) => {
                                        return (97, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (97, 2);
                        }
                        Some(&0x325) => {
                            return (97, 2);
                        }
                        Some(&0x328) => {
                            return (97, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x62) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (98, 2);
                        }
                        Some(&0x323) => {
                            return (98, 2);
                        }
                        Some(&0x331) => {
                            return (98, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x63) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (99, 2);
                        }
                        Some(&0x302) => {
                            return (99, 2);
                        }
                        Some(&0x307) => {
                            return (99, 2);
                        }
                        Some(&0x30c) => {
                            return (99, 2);
                        }
                        Some(&0x327) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (99, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (99, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x64) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (100, 2);
                        }
                        Some(&0x30c) => {
                            return (100, 2);
                        }
                        Some(&0x323) => {
                            return (100, 2);
                        }
                        Some(&0x327) => {
                            return (100, 2);
                        }
                        Some(&0x32d) => {
                            return (100, 2);
                        }
                        Some(&0x331) => {
                            return (100, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x65) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (101, 2);
                        }
                        Some(&0x301) => {
                            return (101, 2);
                        }
                        Some(&0x302) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (101, 3);
                                    }
                                    Some(&0x301) => {
                                        return (101, 3);
                                    }
                                    Some(&0x303) => {
                                        return (101, 3);
                                    }
                                    Some(&0x309) => {
                                        return (101, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (101, 2);
                        }
                        Some(&0x303) => {
                            return (101, 2);
                        }
                        Some(&0x304) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (101, 3);
                                    }
                                    Some(&0x301) => {
                                        return (101, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (101, 2);
                        }
                        Some(&0x306) => {
                            return (101, 2);
                        }
                        Some(&0x307) => {
                            return (101, 2);
                        }
                        Some(&0x308) => {
                            return (101, 2);
                        }
                        Some(&0x309) => {
                            return (101, 2);
                        }
                        Some(&0x30c) => {
                            return (101, 2);
                        }
                        Some(&0x30f) => {
                            return (101, 2);
                        }
                        Some(&0x311) => {
                            return (101, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x302) => {
                                        return (101, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (101, 2);
                        }
                        Some(&0x327) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x306) => {
                                        return (101, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (101, 2);
                        }
                        Some(&0x328) => {
                            return (101, 2);
                        }
                        Some(&0x32d) => {
                            return (101, 2);
                        }
                        Some(&0x330) => {
                            return (101, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x66) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (102, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x67) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (103, 2);
                        }
                        Some(&0x302) => {
                            return (103, 2);
                        }
                        Some(&0x304) => {
                            return (103, 2);
                        }
                        Some(&0x306) => {
                            return (103, 2);
                        }
                        Some(&0x307) => {
                            return (103, 2);
                        }
                        Some(&0x30c) => {
                            return (103, 2);
                        }
                        Some(&0x327) => {
                            return (103, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x68) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x302) => {
                            return (104, 2);
                        }
                        Some(&0x307) => {
                            return (104, 2);
                        }
                        Some(&0x308) => {
                            return (104, 2);
                        }
                        Some(&0x30c) => {
                            return (104, 2);
                        }
                        Some(&0x323) => {
                            return (104, 2);
                        }
                        Some(&0x327) => {
                            return (104, 2);
                        }
                        Some(&0x32e) => {
                            return (104, 2);
                        }
                        Some(&0x331) => {
                            return (104, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x69) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (105, 2);
                        }
                        Some(&0x301) => {
                            return (105, 2);
                        }
                        Some(&0x302) => {
                            return (105, 2);
                        }
                        Some(&0x303) => {
                            return (105, 2);
                        }
                        Some(&0x304) => {
                            return (105, 2);
                        }
                        Some(&0x306) => {
                            return (105, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (105, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (105, 2);
                        }
                        Some(&0x309) => {
                            return (105, 2);
                        }
                        Some(&0x30c) => {
                            return (105, 2);
                        }
                        Some(&0x30f) => {
                            return (105, 2);
                        }
                        Some(&0x311) => {
                            return (105, 2);
                        }
                        Some(&0x323) => {
                            return (105, 2);
                        }
                        Some(&0x328) => {
                            return (105, 2);
                        }
                        Some(&0x330) => {
                            return (105, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x6a) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x302) => {
                            return (106, 2);
                        }
                        Some(&0x30c) => {
                            return (106, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x6b) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (107, 2);
                        }
                        Some(&0x30c) => {
                            return (107, 2);
                        }
                        Some(&0x323) => {
                            return (107, 2);
                        }
                        Some(&0x327) => {
                            return (107, 2);
                        }
                        Some(&0x331) => {
                            return (107, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x6c) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (108, 2);
                        }
                        Some(&0x30c) => {
                            return (108, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (108, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (108, 2);
                        }
                        Some(&0x327) => {
                            return (108, 2);
                        }
                        Some(&0x32d) => {
                            return (108, 2);
                        }
                        Some(&0x331) => {
                            return (108, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x6d) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (109, 2);
                        }
                        Some(&0x307) => {
                            return (109, 2);
                        }
                        Some(&0x323) => {
                            return (109, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x6e) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (110, 2);
                        }
                        Some(&0x301) => {
                            return (110, 2);
                        }
                        Some(&0x303) => {
                            return (110, 2);
                        }
                        Some(&0x307) => {
                            return (110, 2);
                        }
                        Some(&0x30c) => {
                            return (110, 2);
                        }
                        Some(&0x323) => {
                            return (110, 2);
                        }
                        Some(&0x327) => {
                            return (110, 2);
                        }
                        Some(&0x32d) => {
                            return (110, 2);
                        }
                        Some(&0x331) => {
                            return (110, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x6f) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (111, 2);
                        }
                        Some(&0x301) => {
                            return (111, 2);
                        }
                        Some(&0x302) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (111, 3);
                                    }
                                    Some(&0x301) => {
                                        return (111, 3);
                                    }
                                    Some(&0x303) => {
                                        return (111, 3);
                                    }
                                    Some(&0x309) => {
                                        return (111, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (111, 2);
                        }
                        Some(&0x303) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (111, 3);
                                    }
                                    Some(&0x304) => {
                                        return (111, 3);
                                    }
                                    Some(&0x308) => {
                                        return (111, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (111, 2);
                        }
                        Some(&0x304) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (111, 3);
                                    }
                                    Some(&0x301) => {
                                        return (111, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (111, 2);
                        }
                        Some(&0x306) => {
                            return (111, 2);
                        }
                        Some(&0x307) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (111, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (111, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (111, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (111, 2);
                        }
                        Some(&0x309) => {
                            return (111, 2);
                        }
                        Some(&0x30b) => {
                            return (111, 2);
                        }
                        Some(&0x30c) => {
                            return (111, 2);
                        }
                        Some(&0x30f) => {
                            return (111, 2);
                        }
                        Some(&0x311) => {
                            return (111, 2);
                        }
                        Some(&0x31b) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (111, 3);
                                    }
                                    Some(&0x301) => {
                                        return (111, 3);
                                    }
                                    Some(&0x303) => {
                                        return (111, 3);
                                    }
                                    Some(&0x309) => {
                                        return (111, 3);
                                    }
                                    Some(&0x323) => {
                                        return (111, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (111, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x302) => {
                                        return (111, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (111, 2);
                        }
                        Some(&0x328) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (111, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (111, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x70) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (112, 2);
                        }
                        Some(&0x307) => {
                            return (112, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x72) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (114, 2);
                        }
                        Some(&0x307) => {
                            return (114, 2);
                        }
                        Some(&0x30c) => {
                            return (114, 2);
                        }
                        Some(&0x30f) => {
                            return (114, 2);
                        }
                        Some(&0x311) => {
                            return (114, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x304) => {
                                        return (114, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (114, 2);
                        }
                        Some(&0x327) => {
                            return (114, 2);
                        }
                        Some(&0x331) => {
                            return (114, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x73) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x307) => {
                                        return (115, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (115, 2);
                        }
                        Some(&0x302) => {
                            return (115, 2);
                        }
                        Some(&0x307) => {
                            return (115, 2);
                        }
                        Some(&0x30c) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x307) => {
                                        return (115, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (115, 2);
                        }
                        Some(&0x323) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x307) => {
                                        return (115, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (115, 2);
                        }
                        Some(&0x326) => {
                            return (115, 2);
                        }
                        Some(&0x327) => {
                            return (115, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x74) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (116, 2);
                        }
                        Some(&0x308) => {
                            return (116, 2);
                        }
                        Some(&0x30c) => {
                            return (116, 2);
                        }
                        Some(&0x323) => {
                            return (116, 2);
                        }
                        Some(&0x326) => {
                            return (116, 2);
                        }
                        Some(&0x327) => {
                            return (116, 2);
                        }
                        Some(&0x32d) => {
                            return (116, 2);
                        }
                        Some(&0x331) => {
                            return (116, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x75) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (117, 2);
                        }
                        Some(&0x301) => {
                            return (117, 2);
                        }
                        Some(&0x302) => {
                            return (117, 2);
                        }
                        Some(&0x303) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x301) => {
                                        return (117, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (117, 2);
                        }
                        Some(&0x304) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x308) => {
                                        return (117, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (117, 2);
                        }
                        Some(&0x306) => {
                            return (117, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (117, 3);
                                    }
                                    Some(&0x301) => {
                                        return (117, 3);
                                    }
                                    Some(&0x304) => {
                                        return (117, 3);
                                    }
                                    Some(&0x30c) => {
                                        return (117, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (117, 2);
                        }
                        Some(&0x309) => {
                            return (117, 2);
                        }
                        Some(&0x30a) => {
                            return (117, 2);
                        }
                        Some(&0x30b) => {
                            return (117, 2);
                        }
                        Some(&0x30c) => {
                            return (117, 2);
                        }
                        Some(&0x30f) => {
                            return (117, 2);
                        }
                        Some(&0x311) => {
                            return (117, 2);
                        }
                        Some(&0x31b) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (117, 3);
                                    }
                                    Some(&0x301) => {
                                        return (117, 3);
                                    }
                                    Some(&0x303) => {
                                        return (117, 3);
                                    }
                                    Some(&0x309) => {
                                        return (117, 3);
                                    }
                                    Some(&0x323) => {
                                        return (117, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (117, 2);
                        }
                        Some(&0x323) => {
                            return (117, 2);
                        }
                        Some(&0x324) => {
                            return (117, 2);
                        }
                        Some(&0x328) => {
                            return (117, 2);
                        }
                        Some(&0x32d) => {
                            return (117, 2);
                        }
                        Some(&0x330) => {
                            return (117, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x76) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x303) => {
                            return (118, 2);
                        }
                        Some(&0x323) => {
                            return (118, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x77) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (119, 2);
                        }
                        Some(&0x301) => {
                            return (119, 2);
                        }
                        Some(&0x302) => {
                            return (119, 2);
                        }
                        Some(&0x307) => {
                            return (119, 2);
                        }
                        Some(&0x308) => {
                            return (119, 2);
                        }
                        Some(&0x30a) => {
                            return (119, 2);
                        }
                        Some(&0x323) => {
                            return (119, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x78) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (120, 2);
                        }
                        Some(&0x308) => {
                            return (120, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x79) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (121, 2);
                        }
                        Some(&0x301) => {
                            return (121, 2);
                        }
                        Some(&0x302) => {
                            return (121, 2);
                        }
                        Some(&0x303) => {
                            return (121, 2);
                        }
                        Some(&0x304) => {
                            return (121, 2);
                        }
                        Some(&0x307) => {
                            return (121, 2);
                        }
                        Some(&0x308) => {
                            return (121, 2);
                        }
                        Some(&0x309) => {
                            return (121, 2);
                        }
                        Some(&0x30a) => {
                            return (121, 2);
                        }
                        Some(&0x323) => {
                            return (121, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x7a) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (122, 2);
                        }
                        Some(&0x302) => {
                            return (122, 2);
                        }
                        Some(&0x307) => {
                            return (122, 2);
                        }
                        Some(&0x30c) => {
                            return (122, 2);
                        }
                        Some(&0x323) => {
                            return (122, 2);
                        }
                        Some(&0x331) => {
                            return (122, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0xc0) => {
                return (65, 1);
            }
            Some(&0xc1) => {
                return (65, 1);
            }
            Some(&0xc2) => {
                return (65, 1);
            }
            Some(&0xc3) => {
                return (65, 1);
            }
            Some(&0xc4) => {
                return (65, 1);
            }
            Some(&0xc5) => {
                return (65, 1);
            }
            Some(&0xc6) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (198, 2);
                        }
                        Some(&0x304) => {
                            return (198, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0xc7) => {
                return (67, 1);
            }
            Some(&0xc8) => {
                return (69, 1);
            }
            Some(&0xc9) => {
                return (69, 1);
            }
            Some(&0xca) => {
                return (69, 1);
            }
            Some(&0xcb) => {
                return (69, 1);
            }
            Some(&0xcc) => {
                return (73, 1);
            }
            Some(&0xcd) => {
                return (73, 1);
            }
            Some(&0xce) => {
                return (73, 1);
            }
            Some(&0xcf) => {
                return (73, 1);
            }
            Some(&0xd1) => {
                return (78, 1);
            }
            Some(&0xd2) => {
                return (79, 1);
            }
            Some(&0xd3) => {
                return (79, 1);
            }
            Some(&0xd4) => {
                return (79, 1);
            }
            Some(&0xd5) => {
                return (79, 1);
            }
            Some(&0xd6) => {
                return (79, 1);
            }
            Some(&0xd8) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (216, 2);
                        }
                        _ => {}
                    }
                }
                return (79, 1);
            }
            Some(&0xd9) => {
                return (85, 1);
            }
            Some(&0xda) => {
                return (85, 1);
            }
            Some(&0xdb) => {
                return (85, 1);
            }
            Some(&0xdc) => {
                return (85, 1);
            }
            Some(&0xdd) => {
                return (89, 1);
            }
            Some(&0xe0) => {
                return (97, 1);
            }
            Some(&0xe1) => {
                return (97, 1);
            }
            Some(&0xe2) => {
                return (97, 1);
            }
            Some(&0xe3) => {
                return (97, 1);
            }
            Some(&0xe4) => {
                return (97, 1);
            }
            Some(&0xe5) => {
                return (97, 1);
            }
            Some(&0xe6) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (230, 2);
                        }
                        Some(&0x304) => {
                            return (230, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0xe7) => {
                return (99, 1);
            }
            Some(&0xe8) => {
                return (101, 1);
            }
            Some(&0xe9) => {
                return (101, 1);
            }
            Some(&0xea) => {
                return (101, 1);
            }
            Some(&0xeb) => {
                return (101, 1);
            }
            Some(&0xec) => {
                return (105, 1);
            }
            Some(&0xed) => {
                return (105, 1);
            }
            Some(&0xee) => {
                return (105, 1);
            }
            Some(&0xef) => {
                return (105, 1);
            }
            Some(&0xf1) => {
                return (110, 1);
            }
            Some(&0xf2) => {
                return (111, 1);
            }
            Some(&0xf3) => {
                return (111, 1);
            }
            Some(&0xf4) => {
                return (111, 1);
            }
            Some(&0xf5) => {
                return (111, 1);
            }
            Some(&0xf6) => {
                return (111, 1);
            }
            Some(&0xf8) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (248, 2);
                        }
                        _ => {}
                    }
                }
                return (111, 1);
            }
            Some(&0xf9) => {
                return (117, 1);
            }
            Some(&0xfa) => {
                return (117, 1);
            }
            Some(&0xfb) => {
                return (117, 1);
            }
            Some(&0xfc) => {
                return (117, 1);
            }
            Some(&0xfd) => {
                return (121, 1);
            }
            Some(&0xff) => {
                return (121, 1);
            }
            Some(&0x100) => {
                return (65, 1);
            }
            Some(&0x101) => {
                return (97, 1);
            }
            Some(&0x102) => {
                return (65, 1);
            }
            Some(&0x103) => {
                return (97, 1);
            }
            Some(&0x104) => {
                return (65, 1);
            }
            Some(&0x105) => {
                return (97, 1);
            }
            Some(&0x106) => {
                return (67, 1);
            }
            Some(&0x107) => {
                return (99, 1);
            }
            Some(&0x108) => {
                return (67, 1);
            }
            Some(&0x109) => {
                return (99, 1);
            }
            Some(&0x10a) => {
                return (67, 1);
            }
            Some(&0x10b) => {
                return (99, 1);
            }
            Some(&0x10c) => {
                return (67, 1);
            }
            Some(&0x10d) => {
                return (99, 1);
            }
            Some(&0x10e) => {
                return (68, 1);
            }
            Some(&0x10f) => {
                return (100, 1);
            }
            Some(&0x110) => {
                return (68, 1);
            }
            Some(&0x111) => {
                return (100, 1);
            }
            Some(&0x112) => {
                return (69, 1);
            }
            Some(&0x113) => {
                return (101, 1);
            }
            Some(&0x114) => {
                return (69, 1);
            }
            Some(&0x115) => {
                return (101, 1);
            }
            Some(&0x116) => {
                return (69, 1);
            }
            Some(&0x117) => {
                return (101, 1);
            }
            Some(&0x118) => {
                return (69, 1);
            }
            Some(&0x119) => {
                return (101, 1);
            }
            Some(&0x11a) => {
                return (69, 1);
            }
            Some(&0x11b) => {
                return (101, 1);
            }
            Some(&0x11c) => {
                return (71, 1);
            }
            Some(&0x11d) => {
                return (103, 1);
            }
            Some(&0x11e) => {
                return (71, 1);
            }
            Some(&0x11f) => {
                return (103, 1);
            }
            Some(&0x120) => {
                return (71, 1);
            }
            Some(&0x121) => {
                return (103, 1);
            }
            Some(&0x122) => {
                return (71, 1);
            }
            Some(&0x123) => {
                return (103, 1);
            }
            Some(&0x124) => {
                return (72, 1);
            }
            Some(&0x125) => {
                return (104, 1);
            }
            Some(&0x126) => {
                return (72, 1);
            }
            Some(&0x127) => {
                return (104, 1);
            }
            Some(&0x128) => {
                return (73, 1);
            }
            Some(&0x129) => {
                return (105, 1);
            }
            Some(&0x12a) => {
                return (73, 1);
            }
            Some(&0x12b) => {
                return (105, 1);
            }
            Some(&0x12c) => {
                return (73, 1);
            }
            Some(&0x12d) => {
                return (105, 1);
            }
            Some(&0x12e) => {
                return (73, 1);
            }
            Some(&0x12f) => {
                return (105, 1);
            }
            Some(&0x130) => {
                return (73, 1);
            }
            Some(&0x134) => {
                return (74, 1);
            }
            Some(&0x135) => {
                return (106, 1);
            }
            Some(&0x136) => {
                return (75, 1);
            }
            Some(&0x137) => {
                return (107, 1);
            }
            Some(&0x139) => {
                return (76, 1);
            }
            Some(&0x13a) => {
                return (108, 1);
            }
            Some(&0x13b) => {
                return (76, 1);
            }
            Some(&0x13c) => {
                return (108, 1);
            }
            Some(&0x13d) => {
                return (76, 1);
            }
            Some(&0x13e) => {
                return (108, 1);
            }
            Some(&0x140) => {
                return (108, 1);
            }
            Some(&0x141) => {
                return (76, 1);
            }
            Some(&0x142) => {
                return (108, 1);
            }
            Some(&0x143) => {
                return (78, 1);
            }
            Some(&0x144) => {
                return (110, 1);
            }
            Some(&0x145) => {
                return (78, 1);
            }
            Some(&0x146) => {
                return (110, 1);
            }
            Some(&0x147) => {
                return (78, 1);
            }
            Some(&0x148) => {
                return (110, 1);
            }
            Some(&0x14c) => {
                return (79, 1);
            }
            Some(&0x14d) => {
                return (111, 1);
            }
            Some(&0x14e) => {
                return (79, 1);
            }
            Some(&0x14f) => {
                return (111, 1);
            }
            Some(&0x150) => {
                return (79, 1);
            }
            Some(&0x151) => {
                return (111, 1);
            }
            Some(&0x154) => {
                return (82, 1);
            }
            Some(&0x155) => {
                return (114, 1);
            }
            Some(&0x156) => {
                return (82, 1);
            }
            Some(&0x157) => {
                return (114, 1);
            }
            Some(&0x158) => {
                return (82, 1);
            }
            Some(&0x159) => {
                return (114, 1);
            }
            Some(&0x15a) => {
                return (83, 1);
            }
            Some(&0x15b) => {
                return (115, 1);
            }
            Some(&0x15c) => {
                return (83, 1);
            }
            Some(&0x15d) => {
                return (115, 1);
            }
            Some(&0x15e) => {
                return (83, 1);
            }
            Some(&0x15f) => {
                return (115, 1);
            }
            Some(&0x160) => {
                return (83, 1);
            }
            Some(&0x161) => {
                return (115, 1);
            }
            Some(&0x162) => {
                return (84, 1);
            }
            Some(&0x163) => {
                return (116, 1);
            }
            Some(&0x164) => {
                return (84, 1);
            }
            Some(&0x165) => {
                return (116, 1);
            }
            Some(&0x166) => {
                return (84, 1);
            }
            Some(&0x167) => {
                return (116, 1);
            }
            Some(&0x168) => {
                return (85, 1);
            }
            Some(&0x169) => {
                return (117, 1);
            }
            Some(&0x16a) => {
                return (85, 1);
            }
            Some(&0x16b) => {
                return (117, 1);
            }
            Some(&0x16c) => {
                return (85, 1);
            }
            Some(&0x16d) => {
                return (117, 1);
            }
            Some(&0x16e) => {
                return (85, 1);
            }
            Some(&0x16f) => {
                return (117, 1);
            }
            Some(&0x170) => {
                return (85, 1);
            }
            Some(&0x171) => {
                return (117, 1);
            }
            Some(&0x172) => {
                return (85, 1);
            }
            Some(&0x173) => {
                return (117, 1);
            }
            Some(&0x174) => {
                return (87, 1);
            }
            Some(&0x175) => {
                return (119, 1);
            }
            Some(&0x176) => {
                return (89, 1);
            }
            Some(&0x177) => {
                return (121, 1);
            }
            Some(&0x178) => {
                return (89, 1);
            }
            Some(&0x179) => {
                return (90, 1);
            }
            Some(&0x17a) => {
                return (122, 1);
            }
            Some(&0x17b) => {
                return (90, 1);
            }
            Some(&0x17c) => {
                return (122, 1);
            }
            Some(&0x17d) => {
                return (90, 1);
            }
            Some(&0x17e) => {
                return (122, 1);
            }
            Some(&0x17f) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x307) => {
                            return (383, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x180) => {
                return (98, 1);
            }
            Some(&0x181) => {
                return (66, 1);
            }
            Some(&0x182) => {
                return (66, 1);
            }
            Some(&0x183) => {
                return (98, 1);
            }
            Some(&0x187) => {
                return (67, 1);
            }
            Some(&0x188) => {
                return (99, 1);
            }
            Some(&0x18a) => {
                return (68, 1);
            }
            Some(&0x18b) => {
                return (68, 1);
            }
            Some(&0x18c) => {
                return (100, 1);
            }
            Some(&0x191) => {
                return (70, 1);
            }
            Some(&0x192) => {
                return (102, 1);
            }
            Some(&0x193) => {
                return (71, 1);
            }
            Some(&0x197) => {
                return (73, 1);
            }
            Some(&0x198) => {
                return (75, 1);
            }
            Some(&0x199) => {
                return (107, 1);
            }
            Some(&0x19a) => {
                return (108, 1);
            }
            Some(&0x19d) => {
                return (78, 1);
            }
            Some(&0x19e) => {
                return (110, 1);
            }
            Some(&0x19f) => {
                return (79, 1);
            }
            Some(&0x1a0) => {
                return (79, 1);
            }
            Some(&0x1a1) => {
                return (111, 1);
            }
            Some(&0x1a4) => {
                return (80, 1);
            }
            Some(&0x1a5) => {
                return (112, 1);
            }
            Some(&0x1ab) => {
                return (116, 1);
            }
            Some(&0x1ac) => {
                return (84, 1);
            }
            Some(&0x1ad) => {
                return (116, 1);
            }
            Some(&0x1ae) => {
                return (84, 1);
            }
            Some(&0x1af) => {
                return (85, 1);
            }
            Some(&0x1b0) => {
                return (117, 1);
            }
            Some(&0x1b2) => {
                return (86, 1);
            }
            Some(&0x1b3) => {
                return (89, 1);
            }
            Some(&0x1b4) => {
                return (121, 1);
            }
            Some(&0x1b5) => {
                return (90, 1);
            }
            Some(&0x1b6) => {
                return (122, 1);
            }
            Some(&0x1b7) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x30c) => {
                            return (439, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x1ba) => {
                return (658, 1);
            }
            Some(&0x1cd) => {
                return (65, 1);
            }
            Some(&0x1ce) => {
                return (97, 1);
            }
            Some(&0x1cf) => {
                return (73, 1);
            }
            Some(&0x1d0) => {
                return (105, 1);
            }
            Some(&0x1d1) => {
                return (79, 1);
            }
            Some(&0x1d2) => {
                return (111, 1);
            }
            Some(&0x1d3) => {
                return (85, 1);
            }
            Some(&0x1d4) => {
                return (117, 1);
            }
            Some(&0x1d5) => {
                return (85, 1);
            }
            Some(&0x1d6) => {
                return (117, 1);
            }
            Some(&0x1d7) => {
                return (85, 1);
            }
            Some(&0x1d8) => {
                return (117, 1);
            }
            Some(&0x1d9) => {
                return (85, 1);
            }
            Some(&0x1da) => {
                return (117, 1);
            }
            Some(&0x1db) => {
                return (85, 1);
            }
            Some(&0x1dc) => {
                return (117, 1);
            }
            Some(&0x1de) => {
                return (65, 1);
            }
            Some(&0x1df) => {
                return (97, 1);
            }
            Some(&0x1e0) => {
                return (65, 1);
            }
            Some(&0x1e1) => {
                return (97, 1);
            }
            Some(&0x1e2) => {
                return (198, 1);
            }
            Some(&0x1e3) => {
                return (230, 1);
            }
            Some(&0x1e4) => {
                return (71, 1);
            }
            Some(&0x1e5) => {
                return (103, 1);
            }
            Some(&0x1e6) => {
                return (71, 1);
            }
            Some(&0x1e7) => {
                return (103, 1);
            }
            Some(&0x1e8) => {
                return (75, 1);
            }
            Some(&0x1e9) => {
                return (107, 1);
            }
            Some(&0x1ea) => {
                return (79, 1);
            }
            Some(&0x1eb) => {
                return (111, 1);
            }
            Some(&0x1ec) => {
                return (79, 1);
            }
            Some(&0x1ed) => {
                return (111, 1);
            }
            Some(&0x1ee) => {
                return (439, 1);
            }
            Some(&0x1ef) => {
                return (658, 1);
            }
            Some(&0x1f0) => {
                return (106, 1);
            }
            Some(&0x1f4) => {
                return (71, 1);
            }
            Some(&0x1f5) => {
                return (103, 1);
            }
            Some(&0x1f8) => {
                return (78, 1);
            }
            Some(&0x1f9) => {
                return (110, 1);
            }
            Some(&0x1fa) => {
                return (65, 1);
            }
            Some(&0x1fb) => {
                return (97, 1);
            }
            Some(&0x1fc) => {
                return (198, 1);
            }
            Some(&0x1fd) => {
                return (230, 1);
            }
            Some(&0x1fe) => {
                return (79, 1);
            }
            Some(&0x1ff) => {
                return (111, 1);
            }
            Some(&0x200) => {
                return (65, 1);
            }
            Some(&0x201) => {
                return (97, 1);
            }
            Some(&0x202) => {
                return (65, 1);
            }
            Some(&0x203) => {
                return (97, 1);
            }
            Some(&0x204) => {
                return (69, 1);
            }
            Some(&0x205) => {
                return (101, 1);
            }
            Some(&0x206) => {
                return (69, 1);
            }
            Some(&0x207) => {
                return (101, 1);
            }
            Some(&0x208) => {
                return (73, 1);
            }
            Some(&0x209) => {
                return (105, 1);
            }
            Some(&0x20a) => {
                return (73, 1);
            }
            Some(&0x20b) => {
                return (105, 1);
            }
            Some(&0x20c) => {
                return (79, 1);
            }
            Some(&0x20d) => {
                return (111, 1);
            }
            Some(&0x20e) => {
                return (79, 1);
            }
            Some(&0x20f) => {
                return (111, 1);
            }
            Some(&0x210) => {
                return (82, 1);
            }
            Some(&0x211) => {
                return (114, 1);
            }
            Some(&0x212) => {
                return (82, 1);
            }
            Some(&0x213) => {
                return (114, 1);
            }
            Some(&0x214) => {
                return (85, 1);
            }
            Some(&0x215) => {
                return (117, 1);
            }
            Some(&0x216) => {
                return (85, 1);
            }
            Some(&0x217) => {
                return (117, 1);
            }
            Some(&0x218) => {
                return (83, 1);
            }
            Some(&0x219) => {
                return (115, 1);
            }
            Some(&0x21a) => {
                return (84, 1);
            }
            Some(&0x21b) => {
                return (116, 1);
            }
            Some(&0x21e) => {
                return (72, 1);
            }
            Some(&0x21f) => {
                return (104, 1);
            }
            Some(&0x220) => {
                return (78, 1);
            }
            Some(&0x221) => {
                return (100, 1);
            }
            Some(&0x224) => {
                return (90, 1);
            }
            Some(&0x225) => {
                return (122, 1);
            }
            Some(&0x226) => {
                return (65, 1);
            }
            Some(&0x227) => {
                return (97, 1);
            }
            Some(&0x228) => {
                return (69, 1);
            }
            Some(&0x229) => {
                return (101, 1);
            }
            Some(&0x22a) => {
                return (79, 1);
            }
            Some(&0x22b) => {
                return (111, 1);
            }
            Some(&0x22c) => {
                return (79, 1);
            }
            Some(&0x22d) => {
                return (111, 1);
            }
            Some(&0x22e) => {
                return (79, 1);
            }
            Some(&0x22f) => {
                return (111, 1);
            }
            Some(&0x230) => {
                return (79, 1);
            }
            Some(&0x231) => {
                return (111, 1);
            }
            Some(&0x232) => {
                return (89, 1);
            }
            Some(&0x233) => {
                return (121, 1);
            }
            Some(&0x234) => {
                return (108, 1);
            }
            Some(&0x235) => {
                return (110, 1);
            }
            Some(&0x236) => {
                return (116, 1);
            }
            Some(&0x253) => {
                return (98, 1);
            }
            Some(&0x255) => {
                return (99, 1);
            }
            Some(&0x256) => {
                return (100, 1);
            }
            Some(&0x257) => {
                return (100, 1);
            }
            Some(&0x25a) => {
                return (601, 1);
            }
            Some(&0x260) => {
                return (103, 1);
            }
            Some(&0x266) => {
                return (104, 1);
            }
            Some(&0x268) => {
                return (105, 1);
            }
            Some(&0x26b) => {
                return (108, 1);
            }
            Some(&0x26c) => {
                return (108, 1);
            }
            Some(&0x26d) => {
                return (108, 1);
            }
            Some(&0x271) => {
                return (109, 1);
            }
            Some(&0x272) => {
                return (110, 1);
            }
            Some(&0x273) => {
                return (110, 1);
            }
            Some(&0x27c) => {
                return (114, 1);
            }
            Some(&0x27d) => {
                return (114, 1);
            }
            Some(&0x282) => {
                return (115, 1);
            }
            Some(&0x286) => {
                return (643, 1);
            }
            Some(&0x288) => {
                return (116, 1);
            }
            Some(&0x28b) => {
                return (118, 1);
            }
            Some(&0x290) => {
                return (122, 1);
            }
            Some(&0x291) => {
                return (122, 1);
            }
            Some(&0x292) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x30c) => {
                            return (658, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x293) => {
                return (658, 1);
            }
            Some(&0x29d) => {
                return (106, 1);
            }
            Some(&0x2a0) => {
                return (113, 1);
            }
            Some(&0x386) => {
                return (913, 1);
            }
            Some(&0x388) => {
                return (917, 1);
            }
            Some(&0x389) => {
                return (919, 1);
            }
            Some(&0x38a) => {
                return (921, 1);
            }
            Some(&0x38c) => {
                return (927, 1);
            }
            Some(&0x38e) => {
                return (933, 1);
            }
            Some(&0x38f) => {
                return (937, 1);
            }
            Some(&0x390) => {
                return (953, 1);
            }
            Some(&0x391) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (913, 2);
                        }
                        Some(&0x301) => {
                            return (913, 2);
                        }
                        Some(&0x304) => {
                            return (913, 2);
                        }
                        Some(&0x306) => {
                            return (913, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (913, 3);
                                    }
                                    Some(&0x301) => {
                                        return (913, 3);
                                    }
                                    Some(&0x342) => {
                                        return (913, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (913, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (913, 3);
                                    }
                                    Some(&0x301) => {
                                        return (913, 3);
                                    }
                                    Some(&0x342) => {
                                        return (913, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (913, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x395) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (917, 2);
                        }
                        Some(&0x301) => {
                            return (917, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (917, 3);
                                    }
                                    Some(&0x301) => {
                                        return (917, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (917, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (917, 3);
                                    }
                                    Some(&0x301) => {
                                        return (917, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (917, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x397) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (919, 2);
                        }
                        Some(&0x301) => {
                            return (919, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (919, 3);
                                    }
                                    Some(&0x301) => {
                                        return (919, 3);
                                    }
                                    Some(&0x342) => {
                                        return (919, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (919, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (919, 3);
                                    }
                                    Some(&0x301) => {
                                        return (919, 3);
                                    }
                                    Some(&0x342) => {
                                        return (919, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (919, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x399) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (921, 2);
                        }
                        Some(&0x301) => {
                            return (921, 2);
                        }
                        Some(&0x304) => {
                            return (921, 2);
                        }
                        Some(&0x306) => {
                            return (921, 2);
                        }
                        Some(&0x308) => {
                            return (921, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (921, 3);
                                    }
                                    Some(&0x301) => {
                                        return (921, 3);
                                    }
                                    Some(&0x342) => {
                                        return (921, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (921, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (921, 3);
                                    }
                                    Some(&0x301) => {
                                        return (921, 3);
                                    }
                                    Some(&0x342) => {
                                        return (921, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (921, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x39f) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (927, 2);
                        }
                        Some(&0x301) => {
                            return (927, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (927, 3);
                                    }
                                    Some(&0x301) => {
                                        return (927, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (927, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (927, 3);
                                    }
                                    Some(&0x301) => {
                                        return (927, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (927, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3a1) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x314) => {
                            return (929, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3a5) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (933, 2);
                        }
                        Some(&0x301) => {
                            return (933, 2);
                        }
                        Some(&0x304) => {
                            return (933, 2);
                        }
                        Some(&0x306) => {
                            return (933, 2);
                        }
                        Some(&0x308) => {
                            return (933, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (933, 3);
                                    }
                                    Some(&0x301) => {
                                        return (933, 3);
                                    }
                                    Some(&0x342) => {
                                        return (933, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (933, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3a9) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (937, 2);
                        }
                        Some(&0x301) => {
                            return (937, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (937, 3);
                                    }
                                    Some(&0x301) => {
                                        return (937, 3);
                                    }
                                    Some(&0x342) => {
                                        return (937, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (937, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (937, 3);
                                    }
                                    Some(&0x301) => {
                                        return (937, 3);
                                    }
                                    Some(&0x342) => {
                                        return (937, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (937, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3aa) => {
                return (921, 1);
            }
            Some(&0x3ab) => {
                return (933, 1);
            }
            Some(&0x3ac) => {
                return (945, 1);
            }
            Some(&0x3ad) => {
                return (949, 1);
            }
            Some(&0x3ae) => {
                return (951, 1);
            }
            Some(&0x3af) => {
                return (953, 1);
            }
            Some(&0x3b0) => {
                return (965, 1);
            }
            Some(&0x3b1) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (945, 2);
                        }
                        Some(&0x301) => {
                            return (945, 2);
                        }
                        Some(&0x304) => {
                            return (945, 2);
                        }
                        Some(&0x306) => {
                            return (945, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (945, 3);
                                    }
                                    Some(&0x301) => {
                                        return (945, 3);
                                    }
                                    Some(&0x342) => {
                                        return (945, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (945, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (945, 3);
                                    }
                                    Some(&0x301) => {
                                        return (945, 3);
                                    }
                                    Some(&0x342) => {
                                        return (945, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (945, 2);
                        }
                        Some(&0x342) => {
                            return (945, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3b5) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (949, 2);
                        }
                        Some(&0x301) => {
                            return (949, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (949, 3);
                                    }
                                    Some(&0x301) => {
                                        return (949, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (949, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (949, 3);
                                    }
                                    Some(&0x301) => {
                                        return (949, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (949, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3b7) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (951, 2);
                        }
                        Some(&0x301) => {
                            return (951, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (951, 3);
                                    }
                                    Some(&0x301) => {
                                        return (951, 3);
                                    }
                                    Some(&0x342) => {
                                        return (951, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (951, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (951, 3);
                                    }
                                    Some(&0x301) => {
                                        return (951, 3);
                                    }
                                    Some(&0x342) => {
                                        return (951, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (951, 2);
                        }
                        Some(&0x342) => {
                            return (951, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3b9) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (953, 2);
                        }
                        Some(&0x301) => {
                            return (953, 2);
                        }
                        Some(&0x304) => {
                            return (953, 2);
                        }
                        Some(&0x306) => {
                            return (953, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (953, 3);
                                    }
                                    Some(&0x301) => {
                                        return (953, 3);
                                    }
                                    Some(&0x342) => {
                                        return (953, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (953, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (953, 3);
                                    }
                                    Some(&0x301) => {
                                        return (953, 3);
                                    }
                                    Some(&0x342) => {
                                        return (953, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (953, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (953, 3);
                                    }
                                    Some(&0x301) => {
                                        return (953, 3);
                                    }
                                    Some(&0x342) => {
                                        return (953, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (953, 2);
                        }
                        Some(&0x342) => {
                            return (953, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3bf) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (959, 2);
                        }
                        Some(&0x301) => {
                            return (959, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (959, 3);
                                    }
                                    Some(&0x301) => {
                                        return (959, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (959, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (959, 3);
                                    }
                                    Some(&0x301) => {
                                        return (959, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (959, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3c1) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x313) => {
                            return (961, 2);
                        }
                        Some(&0x314) => {
                            return (961, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3c5) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (965, 2);
                        }
                        Some(&0x301) => {
                            return (965, 2);
                        }
                        Some(&0x304) => {
                            return (965, 2);
                        }
                        Some(&0x306) => {
                            return (965, 2);
                        }
                        Some(&0x308) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (965, 3);
                                    }
                                    Some(&0x301) => {
                                        return (965, 3);
                                    }
                                    Some(&0x342) => {
                                        return (965, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (965, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (965, 3);
                                    }
                                    Some(&0x301) => {
                                        return (965, 3);
                                    }
                                    Some(&0x342) => {
                                        return (965, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (965, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (965, 3);
                                    }
                                    Some(&0x301) => {
                                        return (965, 3);
                                    }
                                    Some(&0x342) => {
                                        return (965, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (965, 2);
                        }
                        Some(&0x342) => {
                            return (965, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3c9) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (969, 2);
                        }
                        Some(&0x301) => {
                            return (969, 2);
                        }
                        Some(&0x313) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (969, 3);
                                    }
                                    Some(&0x301) => {
                                        return (969, 3);
                                    }
                                    Some(&0x342) => {
                                        return (969, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (969, 2);
                        }
                        Some(&0x314) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x300) => {
                                        return (969, 3);
                                    }
                                    Some(&0x301) => {
                                        return (969, 3);
                                    }
                                    Some(&0x342) => {
                                        return (969, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (969, 2);
                        }
                        Some(&0x342) => {
                            return (969, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x3ca) => {
                return (953, 1);
            }
            Some(&0x3cb) => {
                return (965, 1);
            }
            Some(&0x3cc) => {
                return (959, 1);
            }
            Some(&0x3cd) => {
                return (965, 1);
            }
            Some(&0x3ce) => {
                return (969, 1);
            }
            Some(&0x3d2) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x301) => {
                            return (978, 2);
                        }
                        Some(&0x308) => {
                            return (978, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x400) => {
                return (1045, 1);
            }
            Some(&0x401) => {
                return (1045, 1);
            }
            Some(&0x40d) => {
                return (1048, 1);
            }
            Some(&0x40e) => {
                return (1059, 1);
            }
            Some(&0x410) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x306) => {
                            return (1040, 2);
                        }
                        Some(&0x308) => {
                            return (1040, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x415) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (1045, 2);
                        }
                        Some(&0x306) => {
                            return (1045, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x416) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x306) => {
                            return (1046, 2);
                        }
                        Some(&0x308) => {
                            return (1046, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x417) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1047, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x418) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (1048, 2);
                        }
                        Some(&0x304) => {
                            return (1048, 2);
                        }
                        Some(&0x308) => {
                            return (1048, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x41e) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1054, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x423) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x304) => {
                            return (1059, 2);
                        }
                        Some(&0x308) => {
                            return (1059, 2);
                        }
                        Some(&0x30b) => {
                            return (1059, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x427) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1063, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x42b) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1067, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x42d) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1069, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x430) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x306) => {
                            return (1072, 2);
                        }
                        Some(&0x308) => {
                            return (1072, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x435) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (1077, 2);
                        }
                        Some(&0x306) => {
                            return (1077, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x436) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x306) => {
                            return (1078, 2);
                        }
                        Some(&0x308) => {
                            return (1078, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x437) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1079, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x438) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x300) => {
                            return (1080, 2);
                        }
                        Some(&0x304) => {
                            return (1080, 2);
                        }
                        Some(&0x308) => {
                            return (1080, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x43e) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1086, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x443) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x304) => {
                            return (1091, 2);
                        }
                        Some(&0x308) => {
                            return (1091, 2);
                        }
                        Some(&0x30b) => {
                            return (1091, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x447) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1095, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x44b) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1099, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x44d) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1101, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x450) => {
                return (1077, 1);
            }
            Some(&0x451) => {
                return (1077, 1);
            }
            Some(&0x45d) => {
                return (1080, 1);
            }
            Some(&0x45e) => {
                return (1091, 1);
            }
            Some(&0x474) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x30f) => {
                            return (1140, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x475) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x30f) => {
                            return (1141, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x476) => {
                return (1140, 1);
            }
            Some(&0x477) => {
                return (1141, 1);
            }
            Some(&0x47c) => {
                return (1120, 1);
            }
            Some(&0x47d) => {
                return (1121, 1);
            }
            Some(&0x48a) => {
                return (1049, 1);
            }
            Some(&0x48b) => {
                return (1081, 1);
            }
            Some(&0x48e) => {
                return (1056, 1);
            }
            Some(&0x48f) => {
                return (1088, 1);
            }
            Some(&0x490) => {
                return (1043, 1);
            }
            Some(&0x491) => {
                return (1075, 1);
            }
            Some(&0x492) => {
                return (1043, 1);
            }
            Some(&0x493) => {
                return (1075, 1);
            }
            Some(&0x494) => {
                return (1043, 1);
            }
            Some(&0x495) => {
                return (1075, 1);
            }
            Some(&0x496) => {
                return (1046, 1);
            }
            Some(&0x497) => {
                return (1078, 1);
            }
            Some(&0x498) => {
                return (1047, 1);
            }
            Some(&0x499) => {
                return (1079, 1);
            }
            Some(&0x49a) => {
                return (1050, 1);
            }
            Some(&0x49b) => {
                return (1082, 1);
            }
            Some(&0x49c) => {
                return (1050, 1);
            }
            Some(&0x49d) => {
                return (1082, 1);
            }
            Some(&0x49e) => {
                return (1050, 1);
            }
            Some(&0x49f) => {
                return (1082, 1);
            }
            Some(&0x4a2) => {
                return (1053, 1);
            }
            Some(&0x4a3) => {
                return (1085, 1);
            }
            Some(&0x4a6) => {
                return (1055, 1);
            }
            Some(&0x4a7) => {
                return (1087, 1);
            }
            Some(&0x4aa) => {
                return (1057, 1);
            }
            Some(&0x4ab) => {
                return (1089, 1);
            }
            Some(&0x4ac) => {
                return (1058, 1);
            }
            Some(&0x4ad) => {
                return (1090, 1);
            }
            Some(&0x4b0) => {
                return (1198, 1);
            }
            Some(&0x4b1) => {
                return (1199, 1);
            }
            Some(&0x4b2) => {
                return (1061, 1);
            }
            Some(&0x4b3) => {
                return (1061, 1);
            }
            Some(&0x4b6) => {
                return (1212, 1);
            }
            Some(&0x4b7) => {
                return (1212, 1);
            }
            Some(&0x4b8) => {
                return (1212, 1);
            }
            Some(&0x4b9) => {
                return (1095, 1);
            }
            Some(&0x4be) => {
                return (1212, 1);
            }
            Some(&0x4bf) => {
                return (1212, 1);
            }
            Some(&0x4c1) => {
                return (1046, 1);
            }
            Some(&0x4c2) => {
                return (1078, 1);
            }
            Some(&0x4c3) => {
                return (1050, 1);
            }
            Some(&0x4c4) => {
                return (1082, 1);
            }
            Some(&0x4c5) => {
                return (1051, 1);
            }
            Some(&0x4c6) => {
                return (1083, 1);
            }
            Some(&0x4c7) => {
                return (1053, 1);
            }
            Some(&0x4c8) => {
                return (1085, 1);
            }
            Some(&0x4c9) => {
                return (1053, 1);
            }
            Some(&0x4ca) => {
                return (1085, 1);
            }
            Some(&0x4cb) => {
                return (1212, 1);
            }
            Some(&0x4cc) => {
                return (1212, 1);
            }
            Some(&0x4cd) => {
                return (1052, 1);
            }
            Some(&0x4ce) => {
                return (1084, 1);
            }
            Some(&0x4d0) => {
                return (1040, 1);
            }
            Some(&0x4d1) => {
                return (1072, 1);
            }
            Some(&0x4d2) => {
                return (1040, 1);
            }
            Some(&0x4d3) => {
                return (1072, 1);
            }
            Some(&0x4d6) => {
                return (1045, 1);
            }
            Some(&0x4d7) => {
                return (1077, 1);
            }
            Some(&0x4d8) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1240, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4d9) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1241, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4da) => {
                return (1240, 1);
            }
            Some(&0x4db) => {
                return (1241, 1);
            }
            Some(&0x4dc) => {
                return (1046, 1);
            }
            Some(&0x4dd) => {
                return (1078, 1);
            }
            Some(&0x4de) => {
                return (1047, 1);
            }
            Some(&0x4df) => {
                return (1079, 1);
            }
            Some(&0x4e2) => {
                return (1048, 1);
            }
            Some(&0x4e3) => {
                return (1080, 1);
            }
            Some(&0x4e4) => {
                return (1048, 1);
            }
            Some(&0x4e5) => {
                return (1080, 1);
            }
            Some(&0x4e6) => {
                return (1054, 1);
            }
            Some(&0x4e7) => {
                return (1086, 1);
            }
            Some(&0x4e8) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1256, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4e9) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x308) => {
                            return (1257, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x4ea) => {
                return (1256, 1);
            }
            Some(&0x4eb) => {
                return (1257, 1);
            }
            Some(&0x4ec) => {
                return (1069, 1);
            }
            Some(&0x4ed) => {
                return (1101, 1);
            }
            Some(&0x4ee) => {
                return (1059, 1);
            }
            Some(&0x4ef) => {
                return (1091, 1);
            }
            Some(&0x4f0) => {
                return (1059, 1);
            }
            Some(&0x4f1) => {
                return (1091, 1);
            }
            Some(&0x4f2) => {
                return (1059, 1);
            }
            Some(&0x4f3) => {
                return (1091, 1);
            }
            Some(&0x4f4) => {
                return (1063, 1);
            }
            Some(&0x4f5) => {
                return (1095, 1);
            }
            Some(&0x4f8) => {
                return (1067, 1);
            }
            Some(&0x4f9) => {
                return (1099, 1);
            }
            Some(&0x5d0) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5b7) => {
                            return (1488, 2);
                        }
                        Some(&0x5b8) => {
                            return (1488, 2);
                        }
                        Some(&0x5bc) => {
                            return (1488, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5d1) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1489, 2);
                        }
                        Some(&0x5bf) => {
                            return (1489, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5d2) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1490, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5d3) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1491, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5d4) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1492, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5d5) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5b9) => {
                            return (1493, 2);
                        }
                        Some(&0x5bc) => {
                            return (1493, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5d6) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1494, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5d8) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1496, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5d9) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5b4) => {
                            return (1497, 2);
                        }
                        Some(&0x5bc) => {
                            return (1497, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5da) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1498, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5db) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1499, 2);
                        }
                        Some(&0x5bf) => {
                            return (1499, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5dc) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1500, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5de) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1502, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5e0) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1504, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5e1) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1505, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5e3) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1507, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5e4) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1508, 2);
                        }
                        Some(&0x5bf) => {
                            return (1508, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5e6) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1510, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5e7) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1511, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5e8) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1512, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5e9) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            if input.len() > 2 {
                                match input.get(2) {
                                    Some(&0x5c1) => {
                                        return (1513, 3);
                                    }
                                    Some(&0x5c2) => {
                                        return (1513, 3);
                                    }
                                    _ => {}
                                }
                            }
                            return (1513, 2);
                        }
                        Some(&0x5c1) => {
                            return (1513, 2);
                        }
                        Some(&0x5c2) => {
                            return (1513, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x5ea) => {
                if input.len() > 1 {
                    match input.get(1) {
                        Some(&0x5bc) => {
                            return (1514, 2);
                        }
                        _ => {}
                    }
                }
                return (input[0], 1);
            }
            Some(&0x1e00) => {
                return (65, 1);
            }
            Some(&0x1e01) => {
                return (97, 1);
            }
            Some(&0x1e02) => {
                return (66, 1);
            }
            Some(&0x1e03) => {
                return (98, 1);
            }
            Some(&0x1e04) => {
                return (66, 1);
            }
            Some(&0x1e05) => {
                return (98, 1);
            }
            Some(&0x1e06) => {
                return (66, 1);
            }
            Some(&0x1e07) => {
                return (98, 1);
            }
            Some(&0x1e08) => {
                return (67, 1);
            }
            Some(&0x1e09) => {
                return (99, 1);
            }
            Some(&0x1e0a) => {
                return (68, 1);
            }
            Some(&0x1e0b) => {
                return (100, 1);
            }
            Some(&0x1e0c) => {
                return (68, 1);
            }
            Some(&0x1e0d) => {
                return (100, 1);
            }
            Some(&0x1e0e) => {
                return (68, 1);
            }
            Some(&0x1e0f) => {
                return (100, 1);
            }
            Some(&0x1e10) => {
                return (68, 1);
            }
            Some(&0x1e11) => {
                return (100, 1);
            }
            Some(&0x1e12) => {
                return (68, 1);
            }
            Some(&0x1e13) => {
                return (100, 1);
            }
            Some(&0x1e14) => {
                return (69, 1);
            }
            Some(&0x1e15) => {
                return (101, 1);
            }
            Some(&0x1e16) => {
                return (69, 1);
            }
            Some(&0x1e17) => {
                return (101, 1);
            }
            Some(&0x1e18) => {
                return (69, 1);
            }
            Some(&0x1e19) => {
                return (101, 1);
            }
            Some(&0x1e1a) => {
                return (69, 1);
            }
            Some(&0x1e1b) => {
                return (101, 1);
            }
            Some(&0x1e1c) => {
                return (69, 1);
            }
            Some(&0x1e1d) => {
                return (101, 1);
            }
            Some(&0x1e1e) => {
                return (70, 1);
            }
            Some(&0x1e1f) => {
                return (102, 1);
            }
            Some(&0x1e20) => {
                return (71, 1);
            }
            Some(&0x1e21) => {
                return (103, 1);
            }
            Some(&0x1e22) => {
                return (72, 1);
            }
            Some(&0x1e23) => {
                return (104, 1);
            }
            Some(&0x1e24) => {
                return (72, 1);
            }
            Some(&0x1e25) => {
                return (104, 1);
            }
            Some(&0x1e26) => {
                return (72, 1);
            }
            Some(&0x1e27) => {
                return (104, 1);
            }
            Some(&0x1e28) => {
                return (72, 1);
            }
            Some(&0x1e29) => {
                return (104, 1);
            }
            Some(&0x1e2a) => {
                return (72, 1);
            }
            Some(&0x1e2b) => {
                return (104, 1);
            }
            Some(&0x1e2c) => {
                return (73, 1);
            }
            Some(&0x1e2d) => {
                return (105, 1);
            }
            Some(&0x1e2e) => {
                return (73, 1);
            }
            Some(&0x1e2f) => {
                return (105, 1);
            }
            Some(&0x1e30) => {
                return (75, 1);
            }
            Some(&0x1e31) => {
                return (107, 1);
            }
            Some(&0x1e32) => {
                return (75, 1);
            }
            Some(&0x1e33) => {
                return (107, 1);
            }
            Some(&0x1e34) => {
                return (75, 1);
            }
            Some(&0x1e35) => {
                return (107, 1);
            }
            Some(&0x1e36) => {
                return (76, 1);
            }
            Some(&0x1e37) => {
                return (108, 1);
            }
            Some(&0x1e38) => {
                return (76, 1);
            }
            Some(&0x1e39) => {
                return (108, 1);
            }
            Some(&0x1e3a) => {
                return (76, 1);
            }
            Some(&0x1e3b) => {
                return (108, 1);
            }
            Some(&0x1e3c) => {
                return (76, 1);
            }
            Some(&0x1e3d) => {
                return (108, 1);
            }
            Some(&0x1e3e) => {
                return (77, 1);
            }
            Some(&0x1e3f) => {
                return (109, 1);
            }
            Some(&0x1e40) => {
                return (77, 1);
            }
            Some(&0x1e41) => {
                return (109, 1);
            }
            Some(&0x1e42) => {
                return (77, 1);
            }
            Some(&0x1e43) => {
                return (109, 1);
            }
            Some(&0x1e44) => {
                return (78, 1);
            }
            Some(&0x1e45) => {
                return (110, 1);
            }
            Some(&0x1e46) => {
                return (78, 1);
            }
            Some(&0x1e47) => {
                return (110, 1);
            }
            Some(&0x1e48) => {
                return (78, 1);
            }
            Some(&0x1e49) => {
                return (110, 1);
            }
            Some(&0x1e4a) => {
                return (78, 1);
            }
            Some(&0x1e4b) => {
                return (110, 1);
            }
            Some(&0x1e4c) => {
                return (79, 1);
            }
            Some(&0x1e4d) => {
                return (111, 1);
            }
            Some(&0x1e4e) => {
                return (79, 1);
            }
            Some(&0x1e4f) => {
                return (111, 1);
            }
            Some(&0x1e50) => {
                return (79, 1);
            }
            Some(&0x1e51) => {
                return (111, 1);
            }
            Some(&0x1e52) => {
                return (79, 1);
            }
            Some(&0x1e53) => {
                return (111, 1);
            }
            Some(&0x1e54) => {
                return (80, 1);
            }
            Some(&0x1e55) => {
                return (112, 1);
            }
            Some(&0x1e56) => {
                return (80, 1);
            }
            Some(&0x1e57) => {
                return (112, 1);
            }
            Some(&0x1e58) => {
                return (82, 1);
            }
            Some(&0x1e59) => {
                return (114, 1);
            }
            Some(&0x1e5a) => {
                return (82, 1);
            }
            Some(&0x1e5b) => {
                return (114, 1);
            }
            Some(&0x1e5c) => {
                return (82, 1);
            }
            Some(&0x1e5d) => {
                return (114, 1);
            }
            Some(&0x1e5e) => {
                return (82, 1);
            }
            Some(&0x1e5f) => {
                return (114, 1);
            }
            Some(&0x1e60) => {
                return (83, 1);
            }
            Some(&0x1e61) => {
                return (115, 1);
            }
            Some(&0x1e62) => {
                return (83, 1);
            }
            Some(&0x1e63) => {
                return (115, 1);
            }
            Some(&0x1e64) => {
                return (83, 1);
            }
            Some(&0x1e65) => {
                return (115, 1);
            }
            Some(&0x1e66) => {
                return (83, 1);
            }
            Some(&0x1e67) => {
                return (115, 1);
            }
            Some(&0x1e68) => {
                return (83, 1);
            }
            Some(&0x1e69) => {
                return (115, 1);
            }
            Some(&0x1e6a) => {
                return (84, 1);
            }
            Some(&0x1e6b) => {
                return (116, 1);
            }
            Some(&0x1e6c) => {
                return (84, 1);
            }
            Some(&0x1e6d) => {
                return (116, 1);
            }
            Some(&0x1e6e) => {
                return (84, 1);
            }
            Some(&0x1e6f) => {
                return (116, 1);
            }
            Some(&0x1e70) => {
                return (84, 1);
            }
            Some(&0x1e71) => {
                return (116, 1);
            }
            Some(&0x1e72) => {
                return (85, 1);
            }
            Some(&0x1e73) => {
                return (117, 1);
            }
            Some(&0x1e74) => {
                return (85, 1);
            }
            Some(&0x1e75) => {
                return (117, 1);
            }
            Some(&0x1e76) => {
                return (85, 1);
            }
            Some(&0x1e77) => {
                return (117, 1);
            }
            Some(&0x1e78) => {
                return (85, 1);
            }
            Some(&0x1e79) => {
                return (117, 1);
            }
            Some(&0x1e7a) => {
                return (85, 1);
            }
            Some(&0x1e7b) => {
                return (117, 1);
            }
            Some(&0x1e7c) => {
                return (86, 1);
            }
            Some(&0x1e7d) => {
                return (118, 1);
            }
            Some(&0x1e7e) => {
                return (86, 1);
            }
            Some(&0x1e7f) => {
                return (118, 1);
            }
            Some(&0x1e80) => {
                return (87, 1);
            }
            Some(&0x1e81) => {
                return (119, 1);
            }
            Some(&0x1e82) => {
                return (87, 1);
            }
            Some(&0x1e83) => {
                return (119, 1);
            }
            Some(&0x1e84) => {
                return (87, 1);
            }
            Some(&0x1e85) => {
                return (119, 1);
            }
            Some(&0x1e86) => {
                return (87, 1);
            }
            Some(&0x1e87) => {
                return (119, 1);
            }
            Some(&0x1e88) => {
                return (87, 1);
            }
            Some(&0x1e89) => {
                return (119, 1);
            }
            Some(&0x1e8a) => {
                return (88, 1);
            }
            Some(&0x1e8b) => {
                return (120, 1);
            }
            Some(&0x1e8c) => {
                return (88, 1);
            }
            Some(&0x1e8d) => {
                return (120, 1);
            }
            Some(&0x1e8e) => {
                return (89, 1);
            }
            Some(&0x1e8f) => {
                return (121, 1);
            }
            Some(&0x1e90) => {
                return (90, 1);
            }
            Some(&0x1e91) => {
                return (122, 1);
            }
            Some(&0x1e92) => {
                return (90, 1);
            }
            Some(&0x1e93) => {
                return (122, 1);
            }
            Some(&0x1e94) => {
                return (90, 1);
            }
            Some(&0x1e95) => {
                return (122, 1);
            }
            Some(&0x1e96) => {
                return (104, 1);
            }
            Some(&0x1e97) => {
                return (116, 1);
            }
            Some(&0x1e98) => {
                return (119, 1);
            }
            Some(&0x1e99) => {
                return (121, 1);
            }
            Some(&0x1e9a) => {
                return (97, 1);
            }
            Some(&0x1e9b) => {
                return (383, 1);
            }
            Some(&0x1ea0) => {
                return (65, 1);
            }
            Some(&0x1ea1) => {
                return (97, 1);
            }
            Some(&0x1ea2) => {
                return (65, 1);
            }
            Some(&0x1ea3) => {
                return (97, 1);
            }
            Some(&0x1ea4) => {
                return (65, 1);
            }
            Some(&0x1ea5) => {
                return (97, 1);
            }
            Some(&0x1ea6) => {
                return (65, 1);
            }
            Some(&0x1ea7) => {
                return (97, 1);
            }
            Some(&0x1ea8) => {
                return (65, 1);
            }
            Some(&0x1ea9) => {
                return (97, 1);
            }
            Some(&0x1eaa) => {
                return (65, 1);
            }
            Some(&0x1eab) => {
                return (97, 1);
            }
            Some(&0x1eac) => {
                return (65, 1);
            }
            Some(&0x1ead) => {
                return (97, 1);
            }
            Some(&0x1eae) => {
                return (65, 1);
            }
            Some(&0x1eaf) => {
                return (97, 1);
            }
            Some(&0x1eb0) => {
                return (65, 1);
            }
            Some(&0x1eb1) => {
                return (97, 1);
            }
            Some(&0x1eb2) => {
                return (65, 1);
            }
            Some(&0x1eb3) => {
                return (97, 1);
            }
            Some(&0x1eb4) => {
                return (65, 1);
            }
            Some(&0x1eb5) => {
                return (97, 1);
            }
            Some(&0x1eb6) => {
                return (65, 1);
            }
            Some(&0x1eb7) => {
                return (97, 1);
            }
            Some(&0x1eb8) => {
                return (69, 1);
            }
            Some(&0x1eb9) => {
                return (101, 1);
            }
            Some(&0x1eba) => {
                return (69, 1);
            }
            Some(&0x1ebb) => {
                return (101, 1);
            }
            Some(&0x1ebc) => {
                return (69, 1);
            }
            Some(&0x1ebd) => {
                return (101, 1);
            }
            Some(&0x1ebe) => {
                return (69, 1);
            }
            Some(&0x1ebf) => {
                return (101, 1);
            }
            Some(&0x1ec0) => {
                return (69, 1);
            }
            Some(&0x1ec1) => {
                return (101, 1);
            }
            Some(&0x1ec2) => {
                return (69, 1);
            }
            Some(&0x1ec3) => {
                return (101, 1);
            }
            Some(&0x1ec4) => {
                return (69, 1);
            }
            Some(&0x1ec5) => {
                return (101, 1);
            }
            Some(&0x1ec6) => {
                return (69, 1);
            }
            Some(&0x1ec7) => {
                return (101, 1);
            }
            Some(&0x1ec8) => {
                return (73, 1);
            }
            Some(&0x1ec9) => {
                return (105, 1);
            }
            Some(&0x1eca) => {
                return (73, 1);
            }
            Some(&0x1ecb) => {
                return (105, 1);
            }
            Some(&0x1ecc) => {
                return (79, 1);
            }
            Some(&0x1ecd) => {
                return (111, 1);
            }
            Some(&0x1ece) => {
                return (79, 1);
            }
            Some(&0x1ecf) => {
                return (111, 1);
            }
            Some(&0x1ed0) => {
                return (79, 1);
            }
            Some(&0x1ed1) => {
                return (111, 1);
            }
            Some(&0x1ed2) => {
                return (79, 1);
            }
            Some(&0x1ed3) => {
                return (111, 1);
            }
            Some(&0x1ed4) => {
                return (79, 1);
            }
            Some(&0x1ed5) => {
                return (111, 1);
            }
            Some(&0x1ed6) => {
                return (79, 1);
            }
            Some(&0x1ed7) => {
                return (111, 1);
            }
            Some(&0x1ed8) => {
                return (79, 1);
            }
            Some(&0x1ed9) => {
                return (111, 1);
            }
            Some(&0x1eda) => {
                return (79, 1);
            }
            Some(&0x1edb) => {
                return (111, 1);
            }
            Some(&0x1edc) => {
                return (79, 1);
            }
            Some(&0x1edd) => {
                return (111, 1);
            }
            Some(&0x1ede) => {
                return (79, 1);
            }
            Some(&0x1edf) => {
                return (111, 1);
            }
            Some(&0x1ee0) => {
                return (79, 1);
            }
            Some(&0x1ee1) => {
                return (111, 1);
            }
            Some(&0x1ee2) => {
                return (79, 1);
            }
            Some(&0x1ee3) => {
                return (111, 1);
            }
            Some(&0x1ee4) => {
                return (85, 1);
            }
            Some(&0x1ee5) => {
                return (117, 1);
            }
            Some(&0x1ee6) => {
                return (85, 1);
            }
            Some(&0x1ee7) => {
                return (117, 1);
            }
            Some(&0x1ee8) => {
                return (85, 1);
            }
            Some(&0x1ee9) => {
                return (117, 1);
            }
            Some(&0x1eea) => {
                return (85, 1);
            }
            Some(&0x1eeb) => {
                return (117, 1);
            }
            Some(&0x1eec) => {
                return (85, 1);
            }
            Some(&0x1eed) => {
                return (117, 1);
            }
            Some(&0x1eee) => {
                return (85, 1);
            }
            Some(&0x1eef) => {
                return (117, 1);
            }
            Some(&0x1ef0) => {
                return (85, 1);
            }
            Some(&0x1ef1) => {
                return (117, 1);
            }
            Some(&0x1ef2) => {
                return (89, 1);
            }
            Some(&0x1ef3) => {
                return (121, 1);
            }
            Some(&0x1ef4) => {
                return (89, 1);
            }
            Some(&0x1ef5) => {
                return (121, 1);
            }
            Some(&0x1ef6) => {
                return (89, 1);
            }
            Some(&0x1ef7) => {
                return (121, 1);
            }
            Some(&0x1ef8) => {
                return (89, 1);
            }
            Some(&0x1ef9) => {
                return (121, 1);
            }
            Some(&0x1f00) => {
                return (945, 1);
            }
            Some(&0x1f01) => {
                return (945, 1);
            }
            Some(&0x1f02) => {
                return (945, 1);
            }
            Some(&0x1f03) => {
                return (945, 1);
            }
            Some(&0x1f04) => {
                return (945, 1);
            }
            Some(&0x1f05) => {
                return (945, 1);
            }
            Some(&0x1f06) => {
                return (945, 1);
            }
            Some(&0x1f07) => {
                return (945, 1);
            }
            Some(&0x1f08) => {
                return (913, 1);
            }
            Some(&0x1f09) => {
                return (913, 1);
            }
            Some(&0x1f0a) => {
                return (913, 1);
            }
            Some(&0x1f0b) => {
                return (913, 1);
            }
            Some(&0x1f0c) => {
                return (913, 1);
            }
            Some(&0x1f0d) => {
                return (913, 1);
            }
            Some(&0x1f0e) => {
                return (913, 1);
            }
            Some(&0x1f0f) => {
                return (913, 1);
            }
            Some(&0x1f10) => {
                return (949, 1);
            }
            Some(&0x1f11) => {
                return (949, 1);
            }
            Some(&0x1f12) => {
                return (949, 1);
            }
            Some(&0x1f13) => {
                return (949, 1);
            }
            Some(&0x1f14) => {
                return (949, 1);
            }
            Some(&0x1f15) => {
                return (949, 1);
            }
            Some(&0x1f18) => {
                return (917, 1);
            }
            Some(&0x1f19) => {
                return (917, 1);
            }
            Some(&0x1f1a) => {
                return (917, 1);
            }
            Some(&0x1f1b) => {
                return (917, 1);
            }
            Some(&0x1f1c) => {
                return (917, 1);
            }
            Some(&0x1f1d) => {
                return (917, 1);
            }
            Some(&0x1f20) => {
                return (951, 1);
            }
            Some(&0x1f21) => {
                return (951, 1);
            }
            Some(&0x1f22) => {
                return (951, 1);
            }
            Some(&0x1f23) => {
                return (951, 1);
            }
            Some(&0x1f24) => {
                return (951, 1);
            }
            Some(&0x1f25) => {
                return (951, 1);
            }
            Some(&0x1f26) => {
                return (951, 1);
            }
            Some(&0x1f27) => {
                return (951, 1);
            }
            Some(&0x1f28) => {
                return (919, 1);
            }
            Some(&0x1f29) => {
                return (919, 1);
            }
            Some(&0x1f2a) => {
                return (919, 1);
            }
            Some(&0x1f2b) => {
                return (919, 1);
            }
            Some(&0x1f2c) => {
                return (919, 1);
            }
            Some(&0x1f2d) => {
                return (919, 1);
            }
            Some(&0x1f2e) => {
                return (919, 1);
            }
            Some(&0x1f2f) => {
                return (919, 1);
            }
            Some(&0x1f30) => {
                return (953, 1);
            }
            Some(&0x1f31) => {
                return (953, 1);
            }
            Some(&0x1f32) => {
                return (953, 1);
            }
            Some(&0x1f33) => {
                return (953, 1);
            }
            Some(&0x1f34) => {
                return (953, 1);
            }
            Some(&0x1f35) => {
                return (953, 1);
            }
            Some(&0x1f36) => {
                return (953, 1);
            }
            Some(&0x1f37) => {
                return (953, 1);
            }
            Some(&0x1f38) => {
                return (921, 1);
            }
            Some(&0x1f39) => {
                return (921, 1);
            }
            Some(&0x1f3a) => {
                return (921, 1);
            }
            Some(&0x1f3b) => {
                return (921, 1);
            }
            Some(&0x1f3c) => {
                return (921, 1);
            }
            Some(&0x1f3d) => {
                return (921, 1);
            }
            Some(&0x1f3e) => {
                return (921, 1);
            }
            Some(&0x1f3f) => {
                return (921, 1);
            }
            Some(&0x1f40) => {
                return (959, 1);
            }
            Some(&0x1f41) => {
                return (959, 1);
            }
            Some(&0x1f42) => {
                return (959, 1);
            }
            Some(&0x1f43) => {
                return (959, 1);
            }
            Some(&0x1f44) => {
                return (959, 1);
            }
            Some(&0x1f45) => {
                return (959, 1);
            }
            Some(&0x1f48) => {
                return (927, 1);
            }
            Some(&0x1f49) => {
                return (927, 1);
            }
            Some(&0x1f4a) => {
                return (927, 1);
            }
            Some(&0x1f4b) => {
                return (927, 1);
            }
            Some(&0x1f4c) => {
                return (927, 1);
            }
            Some(&0x1f4d) => {
                return (927, 1);
            }
            Some(&0x1f50) => {
                return (965, 1);
            }
            Some(&0x1f51) => {
                return (965, 1);
            }
            Some(&0x1f52) => {
                return (965, 1);
            }
            Some(&0x1f53) => {
                return (965, 1);
            }
            Some(&0x1f54) => {
                return (965, 1);
            }
            Some(&0x1f55) => {
                return (965, 1);
            }
            Some(&0x1f56) => {
                return (965, 1);
            }
            Some(&0x1f57) => {
                return (965, 1);
            }
            Some(&0x1f59) => {
                return (933, 1);
            }
            Some(&0x1f5b) => {
                return (933, 1);
            }
            Some(&0x1f5d) => {
                return (933, 1);
            }
            Some(&0x1f5f) => {
                return (933, 1);
            }
            Some(&0x1f60) => {
                return (969, 1);
            }
            Some(&0x1f61) => {
                return (969, 1);
            }
            Some(&0x1f62) => {
                return (969, 1);
            }
            Some(&0x1f63) => {
                return (969, 1);
            }
            Some(&0x1f64) => {
                return (969, 1);
            }
            Some(&0x1f65) => {
                return (969, 1);
            }
            Some(&0x1f66) => {
                return (969, 1);
            }
            Some(&0x1f67) => {
                return (969, 1);
            }
            Some(&0x1f68) => {
                return (937, 1);
            }
            Some(&0x1f69) => {
                return (937, 1);
            }
            Some(&0x1f6a) => {
                return (937, 1);
            }
            Some(&0x1f6b) => {
                return (937, 1);
            }
            Some(&0x1f6c) => {
                return (937, 1);
            }
            Some(&0x1f6d) => {
                return (937, 1);
            }
            Some(&0x1f6e) => {
                return (937, 1);
            }
            Some(&0x1f6f) => {
                return (937, 1);
            }
            Some(&0x1f70) => {
                return (945, 1);
            }
            Some(&0x1f71) => {
                return (945, 1);
            }
            Some(&0x1f72) => {
                return (949, 1);
            }
            Some(&0x1f73) => {
                return (949, 1);
            }
            Some(&0x1f74) => {
                return (951, 1);
            }
            Some(&0x1f75) => {
                return (951, 1);
            }
            Some(&0x1f76) => {
                return (953, 1);
            }
            Some(&0x1f77) => {
                return (953, 1);
            }
            Some(&0x1f78) => {
                return (959, 1);
            }
            Some(&0x1f79) => {
                return (959, 1);
            }
            Some(&0x1f7a) => {
                return (965, 1);
            }
            Some(&0x1f7b) => {
                return (965, 1);
            }
            Some(&0x1f7c) => {
                return (969, 1);
            }
            Some(&0x1f7d) => {
                return (969, 1);
            }
            Some(&0x1f80) => {
                return (945, 1);
            }
            Some(&0x1f81) => {
                return (945, 1);
            }
            Some(&0x1f82) => {
                return (945, 1);
            }
            Some(&0x1f83) => {
                return (945, 1);
            }
            Some(&0x1f84) => {
                return (945, 1);
            }
            Some(&0x1f85) => {
                return (945, 1);
            }
            Some(&0x1f86) => {
                return (945, 1);
            }
            Some(&0x1f87) => {
                return (945, 1);
            }
            Some(&0x1f88) => {
                return (913, 1);
            }
            Some(&0x1f89) => {
                return (913, 1);
            }
            Some(&0x1f8a) => {
                return (913, 1);
            }
            Some(&0x1f8b) => {
                return (913, 1);
            }
            Some(&0x1f8c) => {
                return (913, 1);
            }
            Some(&0x1f8d) => {
                return (913, 1);
            }
            Some(&0x1f8e) => {
                return (913, 1);
            }
            Some(&0x1f8f) => {
                return (913, 1);
            }
            Some(&0x1f90) => {
                return (951, 1);
            }
            Some(&0x1f91) => {
                return (951, 1);
            }
            Some(&0x1f92) => {
                return (951, 1);
            }
            Some(&0x1f93) => {
                return (951, 1);
            }
            Some(&0x1f94) => {
                return (951, 1);
            }
            Some(&0x1f95) => {
                return (951, 1);
            }
            Some(&0x1f96) => {
                return (951, 1);
            }
            Some(&0x1f97) => {
                return (951, 1);
            }
            Some(&0x1f98) => {
                return (919, 1);
            }
            Some(&0x1f99) => {
                return (919, 1);
            }
            Some(&0x1f9a) => {
                return (919, 1);
            }
            Some(&0x1f9b) => {
                return (919, 1);
            }
            Some(&0x1f9c) => {
                return (919, 1);
            }
            Some(&0x1f9d) => {
                return (919, 1);
            }
            Some(&0x1f9e) => {
                return (919, 1);
            }
            Some(&0x1f9f) => {
                return (919, 1);
            }
            Some(&0x1fa0) => {
                return (969, 1);
            }
            Some(&0x1fa1) => {
                return (969, 1);
            }
            Some(&0x1fa2) => {
                return (969, 1);
            }
            Some(&0x1fa3) => {
                return (969, 1);
            }
            Some(&0x1fa4) => {
                return (969, 1);
            }
            Some(&0x1fa5) => {
                return (969, 1);
            }
            Some(&0x1fa6) => {
                return (969, 1);
            }
            Some(&0x1fa7) => {
                return (969, 1);
            }
            Some(&0x1fa8) => {
                return (937, 1);
            }
            Some(&0x1fa9) => {
                return (937, 1);
            }
            Some(&0x1faa) => {
                return (937, 1);
            }
            Some(&0x1fab) => {
                return (937, 1);
            }
            Some(&0x1fac) => {
                return (937, 1);
            }
            Some(&0x1fad) => {
                return (937, 1);
            }
            Some(&0x1fae) => {
                return (937, 1);
            }
            Some(&0x1faf) => {
                return (937, 1);
            }
            Some(&0x1fb0) => {
                return (945, 1);
            }
            Some(&0x1fb1) => {
                return (945, 1);
            }
            Some(&0x1fb2) => {
                return (945, 1);
            }
            Some(&0x1fb3) => {
                return (945, 1);
            }
            Some(&0x1fb4) => {
                return (945, 1);
            }
            Some(&0x1fb6) => {
                return (945, 1);
            }
            Some(&0x1fb7) => {
                return (945, 1);
            }
            Some(&0x1fb8) => {
                return (913, 1);
            }
            Some(&0x1fb9) => {
                return (913, 1);
            }
            Some(&0x1fba) => {
                return (913, 1);
            }
            Some(&0x1fbb) => {
                return (913, 1);
            }
            Some(&0x1fbc) => {
                return (913, 1);
            }
            Some(&0x1fc2) => {
                return (951, 1);
            }
            Some(&0x1fc3) => {
                return (951, 1);
            }
            Some(&0x1fc4) => {
                return (951, 1);
            }
            Some(&0x1fc6) => {
                return (951, 1);
            }
            Some(&0x1fc7) => {
                return (951, 1);
            }
            Some(&0x1fc8) => {
                return (917, 1);
            }
            Some(&0x1fc9) => {
                return (917, 1);
            }
            Some(&0x1fca) => {
                return (919, 1);
            }
            Some(&0x1fcb) => {
                return (919, 1);
            }
            Some(&0x1fcc) => {
                return (919, 1);
            }
            Some(&0x1fd0) => {
                return (953, 1);
            }
            Some(&0x1fd1) => {
                return (953, 1);
            }
            Some(&0x1fd2) => {
                return (953, 1);
            }
            Some(&0x1fd3) => {
                return (953, 1);
            }
            Some(&0x1fd6) => {
                return (953, 1);
            }
            Some(&0x1fd7) => {
                return (953, 1);
            }
            Some(&0x1fd8) => {
                return (921, 1);
            }
            Some(&0x1fd9) => {
                return (921, 1);
            }
            Some(&0x1fda) => {
                return (921, 1);
            }
            Some(&0x1fdb) => {
                return (921, 1);
            }
            Some(&0x1fe0) => {
                return (965, 1);
            }
            Some(&0x1fe1) => {
                return (965, 1);
            }
            Some(&0x1fe2) => {
                return (965, 1);
            }
            Some(&0x1fe3) => {
                return (965, 1);
            }
            Some(&0x1fe4) => {
                return (961, 1);
            }
            Some(&0x1fe5) => {
                return (961, 1);
            }
            Some(&0x1fe6) => {
                return (965, 1);
            }
            Some(&0x1fe7) => {
                return (965, 1);
            }
            Some(&0x1fe8) => {
                return (933, 1);
            }
            Some(&0x1fe9) => {
                return (933, 1);
            }
            Some(&0x1fea) => {
                return (933, 1);
            }
            Some(&0x1feb) => {
                return (933, 1);
            }
            Some(&0x1fec) => {
                return (929, 1);
            }
            Some(&0x1ff2) => {
                return (969, 1);
            }
            Some(&0x1ff3) => {
                return (969, 1);
            }
            Some(&0x1ff4) => {
                return (969, 1);
            }
            Some(&0x1ff6) => {
                return (969, 1);
            }
            Some(&0x1ff7) => {
                return (969, 1);
            }
            Some(&0x1ff8) => {
                return (927, 1);
            }
            Some(&0x1ff9) => {
                return (927, 1);
            }
            Some(&0x1ffa) => {
                return (937, 1);
            }
            Some(&0x1ffb) => {
                return (937, 1);
            }
            Some(&0x1ffc) => {
                return (937, 1);
            }
            Some(&0xfb1d) => {
                return (1497, 1);
            }
            Some(&0xfb2a) => {
                return (1513, 1);
            }
            Some(&0xfb2b) => {
                return (1513, 1);
            }
            Some(&0xfb2c) => {
                return (1513, 1);
            }
            Some(&0xfb2d) => {
                return (1513, 1);
            }
            Some(&0xfb2e) => {
                return (1488, 1);
            }
            Some(&0xfb2f) => {
                return (1488, 1);
            }
            Some(&0xfb30) => {
                return (1488, 1);
            }
            Some(&0xfb31) => {
                return (1489, 1);
            }
            Some(&0xfb32) => {
                return (1490, 1);
            }
            Some(&0xfb33) => {
                return (1491, 1);
            }
            Some(&0xfb34) => {
                return (1492, 1);
            }
            Some(&0xfb35) => {
                return (1493, 1);
            }
            Some(&0xfb36) => {
                return (1494, 1);
            }
            Some(&0xfb38) => {
                return (1496, 1);
            }
            Some(&0xfb39) => {
                return (1497, 1);
            }
            Some(&0xfb3a) => {
                return (1498, 1);
            }
            Some(&0xfb3b) => {
                return (1499, 1);
            }
            Some(&0xfb3c) => {
                return (1500, 1);
            }
            Some(&0xfb3e) => {
                return (1502, 1);
            }
            Some(&0xfb40) => {
                return (1504, 1);
            }
            Some(&0xfb41) => {
                return (1505, 1);
            }
            Some(&0xfb43) => {
                return (1507, 1);
            }
            Some(&0xfb44) => {
                return (1508, 1);
            }
            Some(&0xfb46) => {
                return (1510, 1);
            }
            Some(&0xfb47) => {
                return (1511, 1);
            }
            Some(&0xfb48) => {
                return (1512, 1);
            }
            Some(&0xfb49) => {
                return (1513, 1);
            }
            Some(&0xfb4a) => {
                return (1514, 1);
            }
            Some(&0xfb4b) => {
                return (1493, 1);
            }
            Some(&0xfb4c) => {
                return (1489, 1);
            }
            Some(&0xfb4d) => {
                return (1499, 1);
            }
            Some(&0xfb4e) => {
                return (1508, 1);
            }
            _ => {}
        }
    }
    if !input.is_empty() {
        return (input[0], 1);
    }
    (0, 0)
}

pub fn is_whitespace(ch: u32) -> bool { matches!(ch,
    0xa | 0xd | 0x9 | 0x2028 | 0x2029 | 0x20 | 0xa0 | 0x1680 | 0x180e | 0x2000 | 0x2001 | 0x2002 | 0x2003 | 0x2004 | 0x2005 | 0x2006 | 0x2007 | 0x2008 | 0x2009 | 0x200a | 0x202f | 0x205f | 0x3000)
}
pub fn is_punct(ch: u32) -> bool { matches!(ch,
    0x5f | 0x203f | 0x2040 | 0x2054 | 0x30fb | 0xfe33 | 0xfe34 | 0xfe4d | 0xfe4e | 0xfe4f | 0xff3f | 0xff65 | 0x2d | 0x58a | 0x1806 | 0x2010 | 0x2011 | 0x2012 | 0x2013 | 0x2014 | 0x2015 | 0x301c | 0x3030 | 0x30a0 | 0xfe31 | 0xfe32 | 0xfe58 | 0xfe63 | 0xff0d | 0x28 | 0x5b | 0x7b | 0xf3a | 0xf3c | 0x169b | 0x201a | 0x201e | 0x2045 | 0x207d | 0x208d | 0x2329 | 0x2768 | 0x276a | 0x276c | 0x276e | 0x2770 | 0x2772 | 0x2774 | 0x27c5 | 0x27e6 | 0x27e8 | 0x27ea | 0x27ec | 0x27ee | 0x2983 | 0x2985 | 0x2987 | 0x2989 | 0x298b | 0x298d | 0x298f | 0x2991 | 0x2993 | 0x2995 | 0x2997 | 0x29d8 | 0x29da | 0x29fc | 0x2e22 | 0x2e24 | 0x2e26 | 0x2e28 | 0x3008 | 0x300a | 0x300c | 0x300e | 0x3010 | 0x3014 | 0x3016 | 0x3018 | 0x301a | 0x301d | 0xfd3e | 0xfe17 | 0xfe35 | 0xfe37 | 0xfe39 | 0xfe3b | 0xfe3d | 0xfe3f | 0xfe41 | 0xfe43 | 0xfe47 | 0xfe59 | 0xfe5b | 0xfe5d | 0xff08 | 0xff3b | 0xff5b | 0xff5f | 0xff62 | 0x29 | 0x5d | 0x7d | 0xf3b | 0xf3d | 0x169c | 0x2046 | 0x207e | 0x208e | 0x232a | 0x23b5 | 0x2769 | 0x276b | 0x276d | 0x276f | 0x2771 | 0x2773 | 0x2775 | 0x27e7 | 0x27e9 | 0x27eb | 0x2984 | 0x2986 | 0x2988 | 0x298a | 0x298c | 0x298e | 0x2990 | 0x2992 | 0x2994 | 0x2996 | 0x2998 | 0x29d9 | 0x29db | 0x29fd | 0x3009 | 0x300b | 0x300d | 0x300f | 0x3011 | 0x3015 | 0x3017 | 0x3019 | 0x301b | 0x301e | 0x301f | 0xfd3f | 0xfe36 | 0xfe38 | 0xfe3a | 0xfe3c | 0xfe3e | 0xfe40 | 0xfe42 | 0xfe44 | 0xfe48 | 0xfe5a | 0xfe5c | 0xfe5e | 0xff09 | 0xff3d | 0xff5d | 0xff60 | 0xff63 | 0xbb | 0x2019 | 0x201d | 0x203a | 0xab | 0x2018 | 0x201c | 0x2039 | 0x21 | 0x22 | 0x23 | 0x25 | 0x26 | 0x27 | 0x2a | 0x2c | 0x2e | 0x2f | 0x3a | 0x3b | 0x3f | 0x40 | 0x5c | 0xa1 | 0xb7 | 0xbf | 0x37e | 0x387 | 0x55a | 0x55b | 0x55c | 0x55d | 0x55e | 0x55f | 0x589 | 0x5be | 0x5c0 | 0x5c3 | 0x5f3 | 0x5f4 | 0x60c | 0x60d | 0x61b | 0x61f | 0x66a | 0x66b | 0x66c | 0x66d | 0x6d4 | 0x700 | 0x701 | 0x702 | 0x703 | 0x704 | 0x705 | 0x706 | 0x707 | 0x708 | 0x709 | 0x70a | 0x70b | 0x70c | 0x70d | 0x964 | 0x965 | 0x970 | 0xdf4 | 0xe4f | 0xe5a | 0xe5b | 0xf04 | 0xf05 | 0xf06 | 0xf07 | 0xf08 | 0xf09 | 0xf0a | 0xf0b | 0xf0c | 0xf0d | 0xf0e | 0xf0f | 0xf10 | 0xf11 | 0xf12 | 0xf85 | 0x104a | 0x104b | 0x104c | 0x104d | 0x104e | 0x104f | 0x10fb | 0x1361 | 0x1362 | 0x1363 | 0x1364 | 0x1365 | 0x1366 | 0x1367 | 0x1368 | 0x166d | 0x166e | 0x16eb | 0x16ec | 0x16ed | 0x1735 | 0x1736 | 0x17d4 | 0x17d5 | 0x17d6 | 0x17d8 | 0x17d9 | 0x17da | 0x1800 | 0x1801 | 0x1802 | 0x1803 | 0x1804 | 0x1805 | 0x1807 | 0x1808 | 0x1809 | 0x180a | 0x1944 | 0x1945 | 0x2016 | 0x2017 | 0x2020 | 0x2021 | 0x2022 | 0x2023 | 0x2024 | 0x2025 | 0x2026 | 0x2027 | 0x2030 | 0x2031 | 0x2032 | 0x2033 | 0x2034 | 0x2035 | 0x2036 | 0x2037 | 0x2038 | 0x203b | 0x203c | 0x203d | 0x203e | 0x2041 | 0x2042 | 0x2043 | 0x2047 | 0x2048 | 0x2049 | 0x204a | 0x204b | 0x204c | 0x204d | 0x204e | 0x204f | 0x2050 | 0x2051 | 0x2053 | 0x2057 | 0x23b6 | 0x3001 | 0x3002 | 0x3003 | 0x303d | 0xfe30 | 0xfe45 | 0xfe46 | 0xfe49 | 0xfe4a | 0xfe4b | 0xfe4c | 0xfe50 | 0xfe51 | 0xfe52 | 0xfe54 | 0xfe55 | 0xfe56 | 0xfe57 | 0xfe5f | 0xfe60 | 0xfe61 | 0xfe68 | 0xfe6a | 0xfe6b | 0xff01 | 0xff02 | 0xff03 | 0xff05 | 0xff06 | 0xff07 | 0xff0a | 0xff0c | 0xff0e | 0xff0f | 0xff1a | 0xff1b | 0xff1f | 0xff20 | 0xff3c | 0xff61 | 0xff64)
}
