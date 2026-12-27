use super::Scene;

const fn scene(name: &'static str, words: &'static str, layers: &'static str) -> Scene {
    Scene { name, words, layers }
}

pub const INBOX: Scene = scene(
    "inbox",
    "inbox mail message letter",
    "0:G e80 105 48 4|1:T M34 70l12-25a9 9 0 0 1 8-5h52a9 9 0 0 1 8 5l12 25v6H34z|2b:P r53 20 54 56 6;H r61 29 15 11 3;l M61 50h38M61 59h24M83 31h15M83 38h9|3:P M34 70h24a4 4 0 0 1 3.5 2.1l2.6 4.8a4 4 0 0 0 3.5 2.1h24.8a4 4 0 0 0 3.5-2.1l2.6-4.8A4 4 0 0 1 102 70h24v23a9 9 0 0 1-9 9H43a9 9 0 0 1-9-9z;l M46 90h16;H c114 90 3",
);

pub const SEARCH: Scene = scene(
    "search",
    "result found match search query nothing hit",
    "0:G e78 105 42 4|1@-5 70 62:P r36 20 66 80 8;I c50 36 6;l M62 33h26M62 40h16;I c50 60 6;l M62 57h22M62 64h12;I c50 84 6;l M62 81h26M62 88h18|3b:V c97 62 20;h6 c97 62 21;w2.5 M84 58a14 14 0 0 1 9-9;d9 M114 79l12 12",
);

pub const FOLDER: Scene = scene(
    "folder",
    "project folder workspace collection",
    "0:G e80 105 50 4|1:D M32 44a8 8 0 0 1 8-8h22a8 8 0 0 1 5.7 2.3l4.6 4.6A8 8 0 0 0 78 45h42a8 8 0 0 1 8 8v40H32z|2b@4 80 60:P r52 24 56 60 6;l M62 36h26M62 45h36M62 54h30|3:H M27 64a7 7 0 0 1 7-8h92a7 7 0 0 1 7 8l-4 31a9 9 0 0 1-9 7H40a9 9 0 0 1-9-7z;w3 M42 90h18;L M27 64a7 7 0 0 1 7-8h92a7 7 0 0 1 7 8l-.3 2a7 7 0 0 0-6.700-6H34a7 7 0 0 0-6.700 6z",
);

pub const FILES: Scene = scene(
    "files",
    "file document page doc note",
    "0:G e80 105 42 4|1@-10 80 100:P r50 26 58 74 7;l M60 40h30M60 49h22|2@8 80 100:T r50 24 58 76 7|3b:P M52 22h38l20 20v52a8 8 0 0 1-8 8H60a8 8 0 0 1-8-8z;T M90 22l20 20H96a6 6 0 0 1-6-6z;h M63 46h16;l M63 57h36M63 67h36M63 77h22",
);

pub const CART: Scene = scene(
    "cart",
    "cart basket checkout",
    "0:G e84 107 42 3.5|1b:o r66 16 32 28 6;h2.4 M82 24v12M76 30h12|2:H M42 48h84l-8.500 32a8 8 0 0 1-7.700 6H58a8 8 0 0 1-7.800-6.200z;L M42 48h84l-1.600 6H43.500z;w2.4 M63 60l3 16M84 60v16M105 60l-3 16|3:d4 M24 34h9a6 6 0 0 1 5.800 4.500L52 92a5 5 0 0 0 5 4h56;J c62 101 6,c106 101 6;q c62 101 2,c106 101 2",
);

pub const ORDERS: Scene = scene(
    "orders",
    "order parcel shipment delivery package",
    "0:G e80 105 46 4|1:D M40 58l9-16a7 7 0 0 1 6-3.500h50a7 7 0 0 1 6 3.500l9 16z;S M72 38.500h16l2 19.500H70z|2:T M40 58h80v36a8 8 0 0 1-8 8H48a8 8 0 0 1-8-8z;H M70 58h20v16l-10-6-10 6z;l M50 91h14M50 84h9|3b:P M80 12a16 16 0 0 1 16 16c0 11-16 24-16 24S64 39 64 28a16 16 0 0 1 16-16z;H c80 28 6",
);

pub const CALENDAR: Scene = scene(
    "calendar",
    "event calendar meeting booking schedule appointment day",
    "0:G e80 105 44 4|1:P r36 24 88 78 10;H M36 46V34a10 10 0 0 1 10-10h68a10 10 0 0 1 10 10v12z;L M46 24h68a10 10 0 0 1 10 10v2a10 10 0 0 0-10-10H46a10 10 0 0 0-10 10v-2a10 10 0 0 1 10-10z;d4 M58 18v11M102 18v11|2:I r48 55 12 9 3,r66 55 12 9 3,r84 55 12 9 3,r102 55 12 9 3,r48 70 12 9 3,r102 70 12 9 3,r48 85 12 9 3,r66 85 12 9 3,r84 85 12 9 3|3b:P r64 65 34 19 7;h3.4 M75 74.500l4 4 8-8",
);

pub const CHAT: Scene = scene(
    "chat",
    "chat conversation comment repl discussion",
    "0:G e80 107 42 3|1:P M30 34a11 11 0 0 1 11-11h54a11 11 0 0 1 11 11v24a11 11 0 0 1-11 11H57L44 80V69h-3a11 11 0 0 1-11-11z;l M44 39h42M44 50h26|3b:H M62 64a11 11 0 0 1 11-11h47a11 11 0 0 1 11 11v20a11 11 0 0 1-11 11h-3v11l-13-11H73a11 11 0 0 1-11-11z;L M73 53h47a11 11 0 0 1 11 11v2a11 11 0 0 0-11-11H73a11 11 0 0 0-11 11v-2a11 11 0 0 1 11-11z|4k:q c85 74 3.600,c97 74 3.600,c109 74 3.600",
);

pub const USERS: Scene = scene(
    "users",
    "member user people team contact friend customer teammate",
    "0:G e80 105 42 4|1:P c40 68 19;T c40 63 6.500,M27.500 80a12.500 11 0 0 1 25 0a17.500 17.500 0 0 1-25 0z|1b:o c121 68 18;h M121 61v14M114 68h14|3:P c80 60 31;H c80 51 10,M60 79.500a20 17 0 0 1 40 0a28 28 0 0 1-40 0z",
);

pub const BELL: Scene = scene(
    "bell",
    "notification alert reminder news update",
    "0:G e80 106 34 4|2:P r38 34 84 62 14;l M50 50h14M50 60h8M50 84h20M104 50h8M96 84h14|3s:D M71 86h18a9 9 0 0 1-18 0z;d4.500 M80 22v7;H M80 27a24 24 0 0 1 24 24c0 17 4 22 9 28a4 4 0 0 1-3 6.600H50A4 4 0 0 1 47 79c5-6 9-11 9-28a24 24 0 0 1 24-24z;w3 M65 52a15 15 0 0 1 10-13|4z:i2.600 M112 26h9l-9 11h9M125 12h6l-6 8h6",
);

pub const HEART: Scene = scene(
    "heart",
    "favorite favourite like wish love saved",
    "0:G e80 105 40 4|1@-8 80 100:T r42 30 72 66 10|2@6 80 100:P r46 28 72 68 10|3y:H M82 84C62 71 51 61 51 48a16.500 16.500 0 0 1 31-8 16.500 16.500 0 0 1 31 8c0 13-11 23-31 36z;w3 M60 48a8 8 0 0 1 7-8|4z:H M124 30c-5-3.500-8-6-8-9.500a4.200 4.200 0 0 1 8-2 4.200 4.200 0 0 1 8 2c0 3.500-3 6-8 9.500z",
);

pub const PHOTOS: Scene = scene(
    "photos",
    "photo picture image gallery album",
    "0:G e80 105 42 4|1@-9 80 100:P r44 28 72 70 7;t r51 35 58 46 4|2@7 80 100:P r44 26 72 72 7;T r51 33 58 46 4|3b:P r42 24 76 76 7;t r49 31 62 50 4;H c96 45 6.500;T M49 72l15-17a5 5 0 0 1 7.500 0l22 26H53a4 4 0 0 1-4-4z;D M75 81l14-15a5 5 0 0 1 7 0l15 13a4 4 0 0 1-3.800 2z;l M62 91h36",
);

pub const MUSIC: Scene = scene(
    "music",
    "music song playlist track album podcast",
    "0:G e80 105 44 4|1r:J c98 60 34;g c98 60 28,c98 60 23,c98 60 18;L M98 60l20-27a34 34 0 0 1 9 9z,M98 60L78 87a34 34 0 0 1-9-9z;Q c98 60 11;q c98 60 2.600|3b:P r28 26 68 68 8;d4 M54 74V48l22-5v26;H e48 74 7 5.500,e70 69 7 5.500",
);

pub const VIDEO: Scene = scene(
    "video",
    "video movie film clip recording stream",
    "0:G e80 105 42 4|1:P r28 26 104 72 10;T r35 33 90 50 5;q c108 45 5;t M35 72l22-14 18 11 22-17 28 18v8a5 5 0 0 1-5 5H40a5 5 0 0 1-5-5z;l3.600 M52 90.500h70;h3.600 M38 90.500h26|3y:H c80 58 17;q M75.500 50.500a2 2 0 0 1 3-1.700l12 7.500a2 2 0 0 1 0 3.400l-12 7.500a2 2 0 0 1-3-1.700z",
);

pub const CHART: Scene = scene(
    "chart",
    "chart data report analytic statistic metric insight activity",
    "0:G e80 105 46 4|1:P r28 24 104 78 10;l1.200 M40 42h80M40 56h80M40 70h80|2:T r44 66 13 24 4,r63 56 13 34 4;I r82 72 13 18 4;H r101 46 13 44 4;L r101 46 13 6 4|3w:d2.800 M42 58l20-12 18 10 26-25|3b:P c106 31 6.500;H c106 31 3.500",
);

pub const TABLE: Scene = scene(
    "table",
    "row table record entr list item",
    "0:G e80 105 46 4|1:P r28 26 104 74 9;T M28 41v-6a9 9 0 0 1 9-9h86a9 9 0 0 1 9 9v6z;l M38 33.500h16M72 33.500h12M104 33.500h16;l1.200 M28 61h104M28 80h104;l M38 51h22M72 51h16M108 51h12M38 90h18M72 90h20M108 90h12|3b:P r20 61 112 20 8;H c33 71 5;h M46 71h22;l M78 71h16M108 71h14",
);

pub const CODE: Scene = scene(
    "code",
    "code snippet repo commit deploy key api branch",
    "0:G e80 105 46 4|1:P r28 24 104 76 10;t M28 40v-6a10 10 0 0 1 10-10h84a10 10 0 0 1 10 10v6z;H c39 32 2.800;I c48 32 2.800,c57 32 2.800|2:h4 M42 53h14M52 77h12;l4 M64 53h30M52 65h20M80 65h26M72 77h18M42 89h10|3b:P r84 74 44 34 9;h3.600 M95 85l-5.500 6 5.500 6M117 85l5.500 6-5.500 6M109 83l-6 16",
);

pub const DATABASE: Scene = scene(
    "database",
    "database storage bucket backup cache",
    "0:G e80 107 42 4|1:B M44 78v14c0 6.500 16 12 36 12s36-5.500 36-12V78z;t e80 78 36 11;H c56 96 2.600|2:T M44 54v14c0 6.500 16 12 36 12s36-5.500 36-12V54z;t e80 54 36 11;D c56 72 2.600|3b:H M44 26v14c0 6.500 16 12 36 12s36-5.500 36-12V26z;T e80 26 36 11;q c56 44 2.600",
);

pub const PLUG: Scene = scene(
    "plug",
    "connect integration webhook device source plugin",
    "0:G e80 105 40 3|1:l5 M12 86c18 0 14-26 30-26M148 40c-18 0-12 22-28 22|2d:H r40 45 28 32 9;L M49 45h10a9 9 0 0 1 9 9v2a9 9 0 0 0-9-9H49a9 9 0 0 0-9 9v-2a9 9 0 0 1 9-9z;i4 M69 54h8M69 68h8|2:P r92 45 30 32 9;I r92 51 9 6 3,r92 65 9 6 3|4t:h M82 40l-2-9M89 41l5-7M74 41l-5-7",
);

pub const MAP: Scene = scene(
    "map",
    "map place location address store nearby",
    "0:G e80 105 46 4|1:P M28 42a4 4 0 0 1 2.700-3.800L62 28v64l-29 9.600a4 4 0 0 1-5-3.800z;t M62 28l36 11v64L62 92z;P M98 39l29-9.600a4 4 0 0 1 5 3.800v55.600a4 4 0 0 1-2.700 3.800L98 103z;l5 M36 66c14 2 18-16 34-12M104 88c6-8 14-8 22-20;o M42 86c10-12 24 4 38-8 6-5 10-10 16-14|3b:H M98 14a18 18 0 0 1 18 18c0 13-18 29-18 29S80 45 80 32a18 18 0 0 1 18-18z;q c98 32 6.500",
);

pub const WALLET: Scene = scene(
    "wallet",
    "wallet payment transaction payout balance money card billing",
    "0:G e80 105 46 4|1b@-6 80 60:P r46 16 66 48 7;h M56 27h12;l M56 36h30|2@5 80 60:T r50 29 64 40 6;D M50 38h64v5H50z|3:H r32 42 96 60 11;L M43 42h74a11 11 0 0 1 11 11v2a11 11 0 0 0-11-11H43a11 11 0 0 0-11 11v-2a11 11 0 0 1 11-11z;D M128 62h-22a11 11 0 0 0 0 22h22z;q c107 73 3.600;w2 M42 92h30",
);

pub const INVOICE: Scene = scene(
    "invoice",
    "invoice receipt bill tax expense",
    "0:G e80 107 38 3.500|1@7 80 100:T M52 24h56a6 6 0 0 1 6 6v68H46V30a6 6 0 0 1 6-6z|2b:P M49 18h62a6 6 0 0 1 6 6v80l-7.400-6-7.400 6-7.400-6-7.400 6-7.400-6-7.400 6-7.400-6-7.400 6-7.400-6-7.400 6V24a6 6 0 0 1 6-6z;H r53 28 14 14 4;l M75 31h20M75 39h12M53 54h28M100 54h7M53 64h20M100 64h7;l1.200 M53 74h54;h4 M92 84h15;l M53 84h16",
);

pub const TASKS: Scene = scene(
    "tasks",
    "task todo done caught clear complete everything",
    "0:G e80 105 40 4|1:P r40 24 80 78 10;T r64 17 32 14 6|2:H c56 48 6.500,c56 66 6.500,c56 84 6.500;l M70 48h36M70 66h28M70 84h34|3w:w2.400 M53 48l2.300 2.300 4-4.500M53 66l2.300 2.300 4-4.500M53 84l2.300 2.300 4-4.500|4t:H M126 30c.700 5 2.800 7.100 7.800 7.800-5 .700-7.100 2.800-7.800 7.800-.700-5-2.800-7.100-7.800-7.800 5-.700 7.100-2.800 7.800-7.800zM30 58c.500 3.200 1.800 4.500 5 5-3.200.500-4.500 1.800-5 5-.500-3.200-1.800-4.500-5-5 3.200-.500 4.500-1.800 5-5z",
);

pub const TRASH: Scene = scene(
    "trash",
    "trash bin deleted removed junk spam",
    "0:G e80 106 34 4|2:P M50 48h60l-4.500 46a9 9 0 0 1-9 8h-33a9 9 0 0 1-9-8z;l3.600 M69 60l2 29M80 60v29M91 60l-2 29|3s@-7 50 40:d4 M71 32v-4a5 5 0 0 1 5-5h8a5 5 0 0 1 5 5v4;H r43 31 74 11 5.500;L r46 32.500 68 3 1.500|4b:P M118 66l7-5 8 3 2 8-6 6-8-1-5-5z;l1.600 M121 67l5 3 1 5M129 65l-3 5",
);

pub const ARCHIVE: Scene = scene(
    "archive",
    "archive",
    "0:G e80 105 46 4|1b@-4 80 60:P r56 20 48 50 5;l M66 32h20M66 41h28|2:T M38 58h84v35a9 9 0 0 1-9 9H47a9 9 0 0 1-9-9z|3:H r32 42 96 20 7;L r35 43.500 90 4 2;d5 M70 75h20",
);

pub const SHIELD: Scene = scene(
    "shield",
    "security shield safe protect threat",
    "0:G e80 107 32 4|1:T M80 12c13 9 26 12 40 13v30c0 27-18 41-40 51-22-10-40-24-40-51V25c14-1 27-4 40-13z|2:P M80 22c10 7 20 9.500 31 10.500v23c0 21-14 32-31 40-17-8-31-19-31-40v-23C60 31.500 70 29 80 22z;t M80 22v73.500c-17-8-31-19-31-40v-23C60 31.500 70 29 80 22z|3w:h7 M66 58l10 10 19-21",
);

pub const LOCK: Scene = scene(
    "lock",
    "access permission private lock restricted",
    "0:G e80 105 42 4|1:P r30 30 100 66 12;l M44 46h12M44 56h8M44 82h14M104 46h12M108 82h10|2b:d7 M63 58V44a17 17 0 0 1 34 0v14|3:H r52 54 56 46 12;L M64 54h32a12 12 0 0 1 12 12v2a12 12 0 0 0-12-12H64a12 12 0 0 0-12 12v-2a12 12 0 0 1 12-12z;w5 M80 77v8;q c80 74 5.500",
);

pub const CLOUD: Scene = scene(
    "cloud",
    "cloud server region host",
    "0:G e80 106 34 3|1p:H c110 40 17|2d:T M48 74h40a16 16 0 0 0 2.500-31.800A24 24 0 0 0 44 39.500 17.500 17.500 0 0 0 48 74z|3b:P M58 92h54a19 19 0 0 0 3-37.800A29 29 0 0 0 59 51 20.500 20.500 0 0 0 58 92z;l M62 80h22M94 80h10",
);

pub const OFFLINE: Scene = scene(
    "offline",
    "offline network connection",
    "0:G e80 106 34 3|1d:T M50 66h40a16 16 0 0 0 2.500-31.800A24 24 0 0 0 46 31.500 17.500 17.500 0 0 0 50 66z|2:P M52 92h60a21 21 0 0 0 3.500-41.700A32 32 0 0 0 53 47 22.700 22.700 0 0 0 52 92z|3k:l5 M64 62a25 25 0 0 1 32 0M71 71a14 14 0 0 1 18 0;I c80 79.500 3.600|4b:w8 M62 86l36-37;h4 M62 86l36-37",
);

pub const DOWNLOAD: Scene = scene(
    "download",
    "download export",
    "0:G e80 106 46 4|1:P M32 72h22a5 5 0 0 1 4.300 2.500l3 5A5 5 0 0 0 65.600 82h28.800a5 5 0 0 0 4.300-2.500l3-5A5 5 0 0 1 106 72h22v21a9 9 0 0 1-9 9H41a9 9 0 0 1-9-9z;l M44 92h16|1z:l M56 26v12M104 26v12M62 12v6M98 12v6|3b:H M71 24a3 3 0 0 1 3-3h12a3 3 0 0 1 3 3v19h9.500a3 3 0 0 1 2.200 5L82.200 69a3 3 0 0 1-4.400 0L59.300 48a3 3 0 0 1 2.200-5H71z;L M74 21h4v33h-7V24a3 3 0 0 1 3-3z",
);

pub const UPLOAD: Scene = scene(
    "upload",
    "upload attachment drop import",
    "0:G e80 109 40 3|1:o r26 22 108 80 14|2@-7 60 70:P r44 36 42 52 6;l M52 48h20M52 57h26M52 66h16|2@8 96 70:P r76 38 40 48 6;t r82 44 28 22 3;l M82 76h18|3b:H c80 70 17;w3.600 M80 78.500v-16M73 69l7-7 7 7",
);

pub const LINK: Scene = scene(
    "link",
    "link url shortcut bookmark expired",
    "0:G e80 105 38 3|1:P r26 34 108 58 14;l M40 48h16M40 78h26M104 48h16M98 78h22|2d:h9 M76 73l-6.500 6.500a14 14 0 0 1-19.800-19.800L61.500 48a14 14 0 0 1 19.800 0|2b:d9 M84 53l6.500-6.500a14 14 0 0 1 19.800 19.800L98.500 78a14 14 0 0 1-19.800 0|4t:h M92 30l2-8M100 34l6-5M62 98l-2 7",
);

pub const TAG: Scene = scene(
    "tag",
    "tag label categor coupon discount offer price",
    "0:G e84 106 38 4|1@12 60 40:T M46 38a9 9 0 0 1 9-9h24a9 9 0 0 1 6.400 2.600l28 28a9 9 0 0 1 0 12.800L92 94a9 9 0 0 1-12.800 0l-30.600-30.600A9 9 0 0 1 46 57z|3s:H M46 40a9 9 0 0 1 9-9h26a9 9 0 0 1 6.400 2.600l29 29a9 9 0 0 1 0 12.800L93.400 98.400a9 9 0 0 1-12.800 0l-32-32A9 9 0 0 1 46 60z;q c62 47 5.500;i2.200 M62 47C58 30 44 32 34 18;w3 M82 60l14 14M75 67l9 9",
);

pub const GAME: Scene = scene(
    "game",
    "game player score level match",
    "0:G e80 105 46 4|1:l3 M80 38c0-14 14-8 14-24|3b:P M52 36h56a25 25 0 0 1 24 18.500l6 23A12.500 12.500 0 0 1 117 89L106 78H54L43 89a12.500 12.500 0 0 1-21-11.500l6-23A25 25 0 0 1 52 36z;d7 M54 49v18M45 58h18;H c108 50 4.800;T c99 58 4.800,c117 58 4.800;D c108 66 4.800;l M74 50h12",
);

pub const BOOK: Scene = scene(
    "book",
    "book course lesson chapter article story read post",
    "0:G e80 105 50 4|1:D M24 40a5 5 0 0 1 5-5h102a5 5 0 0 1 5 5v56a5 5 0 0 1-5 5H29a5 5 0 0 1-5-5z|2:P M80 42c-12-9-30-11-49-9v59c19-2 37 0 49 9z;P M80 42c12-9 30-11 49-9v59c-19-2-37 0-49 9z;l M42 47c9-.500 18 1 26 4M42 58c9-.500 18 1 26 4M42 69c7-.300 12 .400 18 2M92 51c8-3 17-4.500 26-4M92 62c8-3 17-4.500 26-4|3b:H M104 24h14v28l-7-5.500-7 5.500z",
);

pub const PLANT: Scene = scene(
    "plant",
    "plant start new fresh first grow",
    "0:G e80 107 30 4|1y:d3.600 M80 76V44|2s:T M79 62C62 62 48 52 46 32c20 0 33 12 33 30z;g M76 58C70 48 62 41 54 37|2y:H M81 50c0-17 12-28 32-28 0 18-13 28-32 28z;g M85 47c6-8 13-13 21-18|3:P M56 76h48l-5 22a7 7 0 0 1-7 5.500H68A7 7 0 0 1 61 98z;P r52 69 56 11 4.500;h3 M72 90h16",
);

pub const DESERT: Scene = scene(
    "desert",
    "empty desert",
    "0p:T c112 40 17|1:t M12 100c18-22 40-24 62-13 24 12 48-12 76 2 0 8-4 13-10 13H22c-6 0-10-1-10-2z|2:h15 M78 96V42;h10 M78 78H66a8 8 0 0 1-8-8V60M78 68h14a8 8 0 0 0 8-8V50;w1.800 M74 48v6M82 58v6M74 70v6M82 82v6|3:P M10 104c22-14 50-13 74-5 22 7 42 4 66-3v4a7 7 0 0 1-7 7H17a7 7 0 0 1-7-3z|4r:i1.600 c40 92 8,M33 88c6 4 10 8 13 9M36 98c2-6 6-10 10-12M32 93c6 0 12-2 15-4",
);

pub const SPACE: Scene = scene(
    "space",
    "space universe galaxy",
    "1t:I c26 34 1.800,c134 28 2.200,c44 94 1.800,c126 90 1.600,c70 14 1.600;H M132 62c.500 3.200 1.800 4.500 5 5-3.200.500-4.500 1.800-5 5-.500-3.200-1.800-4.500-5-5 3.200-.500 4.500-1.800 5-5z|2@-27 78 62:h5 M30 62a48 11 0 0 1 96 0|2:H c78 62 27;L M78 35a27 27 0 0 0-24 39C52 54 62 42 90 38a27 27 0 0 0-12-3z;S M103 52a27 27 0 0 1-45 28c18 4 38-6 45-28z|2@-27 78 62:d5 M30 62a48 11 0 0 0 96 0|3d:P c116 26 8;I c113 24 2,c119 29 1.500",
);

pub const MOON: Scene = scene(
    "moon",
    "quiet night sleep nobody",
    "0t:I c36 36 2,c124 30 1.800,c132 62 2,c50 18 1.600;H M34 58c.600 4 2.200 5.600 6.200 6.200-4 .600-5.600 2.200-6.200 6.200-.600-4-2.200-5.600-6.200-6.200 4-.600 5.600-2.200 6.200-6.200z|2s:H M102 78A35 35 0 1 1 78 20a28 28 0 0 0 24 58z;S M102 78A35 35 0 0 1 48 62c6 16 32 26 54 16z|3d:P M88 100h32a13 13 0 0 0 2-25.800A20 20 0 0 0 84 72a14.200 14.200 0 0 0 4 28z|1d:T M40 100h24a10 10 0 0 0 1.500-19.800A15 15 0 0 0 37 78.500 11 11 0 0 0 40 100z",
);

pub const CAT: Scene = scene(
    "cat",
    "nap rest cat",
    "0:G e80 108 48 3.500|1:T r28 88 104 17 8.500;t r28 88 104 7 3.500|2y:H M50 92c-6 0-8-4-7-10 3-20 20-32 42-32 24 0 38 14 38 32 0 7-4 10-10 10z;S M112 66c8 8 11 26-4 26H84c22 0 32-10 28-26z|3y:d5 M38 74l1-15c.200-2 2.200-2.700 3.700-1.400l7.300 6.400c3-.800 7-.800 10 0l7.300-6.400c1.500-1.300 3.500-.600 3.700 1.400l1 15c1 11-7 18-17 18s-18-7-17-18z;H M38 74l1-15c.200-2 2.200-2.700 3.700-1.400l7.300 6.400c3-.800 7-.800 10 0l7.300-6.400c1.500-1.300 3.500-.600 3.700 1.400l1 15c1 11-7 18-17 18s-18-7-17-18z;L M38 74l1-15c.200-2 2.200-2.700 3.700-1.400l7.300 6.400c3-.800 7-.800 10 0l7.300-6.400c1.500-1.300 3.500-.600 3.700 1.400l1 15c1 11-7 18-17 18s-18-7-17-18z;w2 M44.500 75c1.500 2.300 5 2.300 6.500 0M59 75c1.500 2.300 5 2.300 6.500 0;w1.700 M52 81.500c0 2.200 3 2.200 3 0 0 2.200 3 2.200 3 0|3:d7 M118 86c6 8-6 9-22 9H72|4z:i2.400 M84 34h9l-9 11h9M99 20h7l-7 9h7",
);

pub const COFFEE: Scene = scene(
    "coffee",
    "break coffee pause",
    "0:G e80 108 44 3|1:l M22 98h12M126 98h12|1:T r36 94 88 9 4.500|2:d6 M108 60h6a11 11 0 0 1 0 22h-9|2:P M48 50h62v26a20 20 0 0 1-20 20H68a20 20 0 0 1-20-20z;H M48 62h62v14l-.500 4h-61L48 76z;d3 M66 96h26|3z:h M68 40c-5-6 5-9 0-16M80 40c-5-6 5-9 0-16M92 40c-5-6 5-9 0-16",
);

pub const PLANE: Scene = scene(
    "plane",
    "sent newsletter campaign draft outbox email",
    "0:G e84 106 26 3|1:o M18 96c20 10 44 2 50-14 5-14-14-18-15-6-1 10 13 13 22 7|3b:P M30 56a2 2 0 0 1 .300-3.700L134 18 92 92a2 2 0 0 1-3.300.300L74 74z;T M58 66L134 18 74 74l-4 20a2 2 0 0 1-3.600.700z;H M74 74l14 18.500-18 5.500a2 2 0 0 1-2.500-2.300z",
);

pub const ROBOT: Scene = scene(
    "robot",
    "assistant bot agent robot model prompt",
    "0:G e80 107 34 3.500|1:P M56 86h48a10 10 0 0 1 10 10v2a5 5 0 0 1-5 5H51a5 5 0 0 1-5-5v-2a10 10 0 0 1 10-10z;h3 M74 95h12|2b:i3 M80 32V20;H c80 17 5.500;D r38 48 10 20 5,r112 48 10 20 5;P r44 30 72 54 18|3b:J r53 41 54 30 13|4k:h5 M69 53v6M91 53v6",
);

pub const SERVER: Scene = scene(
    "server",
    "error fail crash problem wrong",
    "0:G e80 106 44 4|1:P r36 20 88 25 8;I c51 32.500 3.500,c62 32.500 3.500;l M82 32.500h28;P r36 76 88 25 8;I c51 88.500 3.500,c62 88.500 3.500;l M82 88.500h28|2s@-5 40 60:P r36 48 88 25 8;H c51 60.500 3.500;I c62 60.500 3.500;l M100 60.500h10|4p:p M91 40L73 66h11l-5 21 21-28H88z;H M89 44L76.500 63.500H87L83 80l14-19.500H86.500z",
);

pub const CRANE: Scene = scene(
    "crane",
    "maintenance setup build",
    "0:G e78 107 54 3|1:d4 M46 102V24M46 24l-18 14M46 24l62 12;d3 M26 38h92|1:D r34 98 24 6 3,r24 36 14 12 3|1:P r74 82 26 20 5,r104 82 26 20 5;T r89 60 26 20 5|3s:i2 M108 38v8;H r92 45 32 15 5;w2.400 M99 52.500h10",
);

pub const HOURGLASS: Scene = scene(
    "hourglass",
    "wait pending soon progress queue",
    "0:G e80 108 32 3.500|2:P M56 28h48v10c0 14-15 15-15 24s15 10 15 24v10H56V86c0-14 15-15 15-24S56 52 56 38z|2:H M62 42h36c-3 9-13 10-15 18h-6c-2-8-12-9-15-18zM61 92v-5c1-9 12-13 19-13s18 4 19 13v5z;h2.400 M80 58v20|3:D r48 18 64 12 6,r48 94 64 12 6;L r52 20 56 3 1.500",
);

pub const MAIL: Scene = scene(
    "mail",
    "verify confirm email",
    "0:G e80 107 46 3.500|1:T M32 54l41-25a13 13 0 0 1 14 0l41 25v10H32z|2b:P r46 18 68 66 7;H r55 28 16 12 3;l M79 30h24M79 38h14M55 52h50M55 61h32|3:P M32 56l41 26a13 13 0 0 0 14 0l41-26v38a9 9 0 0 1-9 9H41a9 9 0 0 1-9-9z;l1.600 M35 100l30-21M125 100L95 79",
);

pub const ROCKET: Scene = scene(
    "rocket",
    "launch rocket release live",
    "0t:I c30 30 1.800,c132 42 2,c36 74 1.800,c120 18 1.600|1f:H M70 80h20c1 9-5 14-10 24-5-10-11-15-10-24z;q M75 80h10c.500 5-2.500 8-5 13-2.500-5-5.500-8-5-13z|2b:D M62 52L48 68v17l16-9zM98 52l14 16v17l-16-9z;P M80 10c13 10 20 27 20 44 0 10-2 19-5 26H65c-3-7-5-16-5-26 0-17 7-34 20-44z;T M80 10c5 4 9 9 12.500 15h-25C71 19 75 14 80 10z;H c80 46 8.500;q c80 46 4|3d:P M26 108h34a9 9 0 0 0 0-18 13 13 0 0 0-24-3 11 11 0 0 0-10 21zM98 108h34a10 10 0 0 0 1-20 14 14 0 0 0-26-1 10.500 10.500 0 0 0-9 21z",
);

pub const TROPHY: Scene = scene(
    "trophy",
    "trophy win award achievement badge goal leaderboard",
    "0:G e80 107 34 4|1:d5 M56 32H44c0 16 5 24 17 25M104 32h12c0 16-5 24-17 25|2:H M54 20h52v28a26 26 0 0 1-52 0z;L M54 20h9v28c0 10 4 18 9 23-11-3-18-12-18-23z;D M75 73h10l2 15H73z|2:P r58 87 44 15 6;h M72 94.500h16|3y:q M80 31l4.200 8.600 9.400 1.300-6.800 6.600 1.700 9.300L80 52.300l-8.500 4.500 1.700-9.300-6.800-6.600 9.400-1.300z|4t:H M126 60c.600 4 2.200 5.600 6.200 6.200-4 .600-5.600 2.200-6.200 6.200-.600-4-2.200-5.600-6.200-6.200 4-.600 5.600-2.200 6.200-6.200z;I c32 26 2,c128 24 2,c30 72 1.800",
);

pub const GIFT: Scene = scene(
    "gift",
    "gift reward promo surprise",
    "0:G e80 106 42 4|1:P M42 58h76v36a8 8 0 0 1-8 8H50a8 8 0 0 1-8-8z;H r72 58 16 44 0|3b@-4 80 50:d5 M80 38C70 18 52 20 54 30c1 7 15 9 26 8 11 1 25-1 26-8 2-10-16-12-26 8z;P r36 38 88 20 6;H r71 38 18 20 0;L r71 38 18 4 0|4t:H c30 34 2.500,c132 30 2.500,c128 74 2;I c24 62 2.200,c118 18 2",
);

pub const TICKET: Scene = scene(
    "ticket",
    "ticket seat reservation trip flight",
    "0:G e80 105 46 4|1@9 80 60:T M34 38h92a7 7 0 0 1 7 7v9a8 8 0 0 0 0 16v9a7 7 0 0 1-7 7H34a7 7 0 0 1-7-7v-9a8 8 0 0 0 0-16v-9a7 7 0 0 1 7-7z|3b@-7 80 60:P M34 34h92a7 7 0 0 1 7 7v11a8 8 0 0 0 0 16v11a7 7 0 0 1-7 7H34a7 7 0 0 1-7-7V68a8 8 0 0 0 0-16V41a7 7 0 0 1 7-7z;H r38 45 20 30 5;l M67 48h28M67 58h18M67 72h22;l2 M106 40v5M106 51v5M106 62v5M106 73v5;h3 M115 50v20M121 50v20",
);

pub const GLOBE: Scene = scene(
    "globe",
    "domain site language country region world",
    "0:G e80 108 30 3.500|1:l3 M50 24a43 43 0 0 0 58 63;d4 M78 96v8M64 105h30|2:T c84 54 33;H M62 30c10-6 18 0 17 6s-12 4-12 12 9 6 9 14-6 10-6 16c-12-5-19-14-19-24 0-10 5-19 11-24zM96 24c12 5 21 16 21 30 0 9-3 16-9 22-5-3-2-9-6-13s-13-3-13-11 9-7 9-14-6-9-2-14z;L M84 21a33 33 0 0 0-33 33c0 6 1.500 12 5 17-1-24 12-42 36-49a33 33 0 0 0-8-1z|4b:P c122 32 9;h2.600 M118 32l3 3 5.500-6",
);

pub const BROWSER: Scene = scene(
    "browser",
    "browser website tab window",
    "0:G e80 105 46 4|1:P r28 22 104 80 10;T M28 40v-8a10 10 0 0 1 10-10h84a10 10 0 0 1 10 10v8z;H c39 31 2.800;I c48 31 2.800,c57 31 2.800;p r68 27 54 8 4|2:I r40 50 34 40 6;l M84 54h36M84 64h26M84 74h32|3b:H c112 88 16;w3.600 M112 80v9M112 95.500v.010",
);

pub const CARD: Scene = scene(
    "card",
    "decline pay",
    "0:G e80 105 44 4|1@-10 70 60:T r30 28 90 56 9|2@4 76 60:P r32 32 90 58 9;J r32 44 90 11 0;H r42 66 16 11 3;l M66 72h20M42 82h12|4b:H c118 34 15;w3.800 M112.500 28.500l11 11M123.500 28.500l-11 11",
);

pub const FLAG: Scene = scene(
    "flag",
    "finish milestone step onboarding",
    "0:G e76 107 46 3|1:T M20 102c16-20 38-26 56-16 18-14 44-6 64 14 1 1 0 4-3 4H24c-4 0-5-1-4-2z|2:d4.500 M62 98V18|2s:H M62 20c16-8 30 8 50 0v34c-20 8-34-8-50 0z;L M62 20c5-2.500 10-2.600 15-1.700v34C72 51.400 67 51.500 62 54z|3:P M14 106c12-14 30-18 48-10 20 9 50-4 78 8a2 2 0 0 1-1 3H16a2 2 0 0 1-2-1z",
);

pub const SIGN: Scene = scene(
    "sign",
    "route lost path direction",
    "0:G e80 107 40 3|1:D r76 14 8 92 4|2s:H M50 22h52a4 4 0 0 1 2.800 1.200l10 10a4 4 0 0 1 0 5.600l-10 10A4 4 0 0 1 102 50H50a5 5 0 0 1-5-5V27a5 5 0 0 1 5-5z;w3 M56 36h30|3:P M58 56h48a5 5 0 0 1 5 5v14a5 5 0 0 1-5 5H58a4 4 0 0 1-2.800-1.200l-8-8a4 4 0 0 1 0-5.600l8-8A4 4 0 0 1 58 56z;l M66 68h34|4:P M20 107c4-10 16-14 26-8 8-8 22-6 28 2 10-8 24-7 30 0 10-7 28-5 34 6z",
);

pub const BANK: Scene = scene(
    "bank",
    "bank transfer",
    "0:G e80 106 48 3.500|1:t r40 46 80 44 0;T r46 50 11 38 3,r66 50 11 38 3,r104 50 11 38 3|2:P M76 14.500a8 8 0 0 1 8 0l42 23a4 4 0 0 1-2 7.500H36a4 4 0 0 1-2-7.500z;H c80 32 5.500;P r30 88 100 13 5|3b:H r85 50 11 38 3;L r85 50 4 38 2",
);

pub const STAR: Scene = scene(
    "star",
    "review rating feedback testimonial star",
    "0:G e80 105 40 4|1:P r30 42 100 56 11;l M44 82h36M44 90h20;I c114 86 5|3y:H M80 14l11.500 23.400 25.800 3.700-18.700 18.200 4.400 25.700L80 72.900 57 85l4.400-25.700L42.700 41.100l25.800-3.700z;L M80 14v58.900L57 85l4.400-25.700L42.700 41.100l25.800-3.700z|4t:H M128 24c.500 3.200 1.800 4.500 5 5-3.200.500-4.500 1.800-5 5-.500-3.200-1.800-4.500-5-5 3.200-.500 4.500-1.800 5-5zM30 26c.500 3.200 1.800 4.500 5 5-3.200.500-4.500 1.800-5 5-.500-3.200-1.800-4.500-5-5 3.200-.500 4.500-1.800 5-5z",
);

pub const PHONE: Scene = scene(
    "phone",
    "app phone mobile sms call",
    "0:G e80 108 32 3.500|1:P r54 12 52 92 11;t r59 17 42 82 7;I r72 20 16 4 2|2:T r65 32 30 26 6;l M65 68h30M65 76h18;H r65 85 30 8 4|4b:H c108 40 14;w3.400 M108 33.500v12M102.500 40l5.500 5.500 5.500-5.500",
);

pub const FILTER: Scene = scene(
    "filter",
    "filter",
    "0:G e80 110 28 3|1b:P r20 14 48 20 10;H c32 24 4;l M42 24h16;P r74 10 62 20 10;I c86 20 4;l M96 20h28|3:H M45 46h70a5 5 0 0 1 3.800 8.200L93 82v14a5 5 0 0 1-2.500 4.300l-15.500 8.700A5.300 5.300 0 0 1 67 104.500V82L41.200 54.200A5 5 0 0 1 45 46z;L M45 46h70a5 5 0 0 1 4.800 6H40.200a5 5 0 0 1 4.800-6z;S M80 82h13v14a5 5 0 0 1-2.500 4.300L80 106z",
);

pub const SCENES: [Scene; 60] = [
    FILTER, INBOX, SEARCH, FOLDER, FILES, CART, ORDERS, CALENDAR, CHAT, USERS, BELL, HEART, PHOTOS, MUSIC, VIDEO, CHART, TABLE, CODE, DATABASE, PLUG, MAP, WALLET, INVOICE, TASKS, TRASH, ARCHIVE, SHIELD, LOCK, CLOUD, OFFLINE, DOWNLOAD, UPLOAD, LINK, TAG,
    GAME, BOOK, PLANT, DESERT, SPACE, MOON, CAT, COFFEE, PLANE, ROBOT, SERVER, CRANE, HOURGLASS, MAIL, ROCKET, TROPHY, GIFT, TICKET, GLOBE, BROWSER, CARD, FLAG, SIGN, BANK, STAR, PHONE,
];
