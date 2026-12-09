#!/usr/bin/env node
// Renders the README illustration cards to docs/images/card-<name>-<theme>.png.
// GitHub strips CSS and SVG from READMEs, so the cards ship as PNGs; this file is their source.
// Usage: node docs/cards/build.js [name...]   (needs Google Chrome or Edge, and python3 with Pillow for trimming)
const fs=require('node:fs');const path=require('node:path');const os=require('node:os');const {execFileSync}=require('node:child_process');

const CSS=`
:root{--bg:#ffffff;--card:#f6f8fa;--soft:#ffffff;--line:#d8dee4;--text:#1f2328;--muted:#59636e;--faint:#8c959f;
 --teal:#0f9d7a;--teal-soft:#e3f6f0;--blue:#2f6fdd;--blue-soft:#e8f0fc;--violet:#6a4ce2;--violet-soft:#efebfc;
 --amber:#b97c00;--amber-soft:#fdf3dc;--red:#cf3b3b;--red-soft:#fdeaea;--green:#1a7f37;--green-soft:#e6f4e8;--arrow:#8c959f}
:root.dark{--bg:#0d1117;--card:#161b22;--soft:#0d1117;--line:#30363d;--text:#e6edf3;--muted:#9198a1;--faint:#6e7681;
 --teal:#3fc8a4;--teal-soft:#0f2a24;--blue:#58a6ff;--blue-soft:#132339;--violet:#a28ff2;--violet-soft:#221d3a;
 --amber:#e3a521;--amber-soft:#2e2510;--red:#f07171;--red-soft:#3a1c1c;--green:#3fb950;--green-soft:#132a17;--arrow:#6e7681}
*{box-sizing:border-box}
body{margin:0;background:var(--bg);color:var(--text);font:15px/1.5 -apple-system,BlinkMacSystemFont,"Segoe UI",Inter,Roboto,sans-serif;width:960px;padding:8px}
section{background:var(--card);border:1px solid var(--line);border-radius:16px;padding:22px 24px}
h1{font-size:34px;line-height:1.1;margin:0 0 6px;letter-spacing:-.025em}
h3{font-size:16px;margin:0 0 2px}
.note{font-size:13px;color:var(--muted)}
.sec-h{display:flex;align-items:center;gap:12px;margin-bottom:16px}
.ico{width:40px;height:40px;border-radius:12px;display:grid;place-items:center;flex:none}
.ico svg,.ic svg{width:22px;height:22px}
.grid{display:grid;gap:12px}.g2{grid-template-columns:repeat(2,1fr)}.g3{grid-template-columns:repeat(3,1fr)}.g4{grid-template-columns:repeat(4,1fr)}
.sc{border:1px solid var(--line);border-radius:14px;padding:16px;background:var(--soft);position:relative}
.sc .num{position:absolute;top:12px;right:14px;font-size:12px;font-weight:750;color:var(--faint)}
.sc .ic{width:40px;height:40px;border-radius:12px;display:grid;place-items:center;margin-bottom:10px}
.sc h3{font-size:15px}
.sc ul{margin:6px 0 0;padding-left:16px;font-size:13px;color:var(--muted)}.sc li{margin:3px 0}
.sc.you{border-style:dashed;border-width:1.5px}
.stat{border:1px solid var(--line);border-radius:14px;padding:14px 16px;background:var(--soft)}
.stat .v{font-size:28px;font-weight:800;letter-spacing:-.03em;line-height:1}
.stat .l{font-size:12.5px;color:var(--muted);margin-top:6px}
kbd,code{font:12px ui-monospace,SFMono-Regular,Menlo,monospace;background:var(--card);border:1px solid var(--line);border-radius:6px;padding:1px 5px;color:var(--text)}
svg.ill{width:100%;height:auto;display:block}
svg text{font-family:inherit}
.t1{fill:var(--text);font-size:14px;font-weight:700}.t2{fill:var(--muted);font-size:12px}.t3{fill:var(--faint);font-size:11px;font-weight:700;letter-spacing:.08em}
.mono{font-family:ui-monospace,SFMono-Regular,Menlo,monospace;font-size:11.5px}
.warn{display:flex;gap:10px;align-items:flex-start;margin-top:14px;border:1px solid var(--amber);background:var(--amber-soft);border-radius:12px;padding:10px 14px;font-size:13px}
`;

// 24x24 stroke icons, drawn for these cards.
const P={
  window:'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M3 9h18M8 9v11"/>',
  folder:'<path d="M3 7a2 2 0 0 1 2-2h4l2 2h8a2 2 0 0 1 2 2v8a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>',
  chat:'<path d="M4 5h16v11H9l-5 4z"/>',
  phone:'<rect x="7" y="2.5" width="10" height="19" rx="2.5"/><path d="M11 18h2"/>',
  term:'<rect x="3" y="4" width="18" height="16" rx="2"/><path d="M7 9l3 3-3 3M12 15h5"/>',
  image:'<rect x="3" y="4" width="18" height="16" rx="2"/><circle cx="9" cy="10" r="1.8"/><path d="M21 16l-5-5-9 9"/>',
  shield:'<path d="M12 3l8 3v6c0 4.5-3.4 8-8 9-4.6-1-8-4.5-8-9V6z"/><path d="M8.5 12l2.5 2.5 4.5-5"/>',
  gauge:'<path d="M4 17a8 8 0 1 1 16 0"/><path d="M12 17l4-5"/>',
  plug:'<path d="M9 3v5M15 3v5M6 8h12v3a6 6 0 0 1-12 0zM12 17v4"/>',
  download:'<path d="M12 4v11M7 10l5 5 5-5M5 20h14"/>',
  puzzle:'<path d="M5 8h3a2 2 0 1 1 4 0h3v3a2 2 0 1 1 0 4v3H5z"/>',
  rocket:'<path d="M12 3c3 2 5 5 5 9l-2 4H9l-2-4c0-4 2-7 5-9z"/><circle cx="12" cy="10" r="1.6"/><path d="M9 16l-2 4M15 16l2 4"/>',
  send:'<path d="M4 12l16-8-6 16-3-6z"/>',
  lock:'<rect x="5" y="10" width="14" height="10" rx="2"/><path d="M8 10V7a4 4 0 0 1 8 0v3"/>',
  queue:'<path d="M5 6h14M5 12h14M5 18h9"/>',
  key:'<circle cx="8" cy="14" r="4"/><path d="M11 11l8-8M16 6l3 3"/>',
  chip:'<rect x="6" y="6" width="12" height="12" rx="2"/><path d="M9 2v4M15 2v4M9 18v4M15 18v4M2 9h4M2 15h4M18 9h4M18 15h4"/>',
};
const DEFS='<svg width="0" height="0" style="position:absolute"><defs>'+Object.entries(P).map(([k,v])=>`<symbol id="i-${k}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">${v}</symbol>`).join('')
  +'<marker id="arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M0,0 L10,5 L0,10 z" fill="var(--arrow)"/></marker></defs></svg>';
const ic=(name,c)=>`<div class="ic" style="background:var(--${c}-soft);color:var(--${c})"><svg><use href="#i-${name}"/></svg></div>`;
const head=(name,c,title,note)=>`<div class="sec-h"><div class="ico" style="background:var(--${c}-soft);color:var(--${c})"><svg><use href="#i-${name}"/></svg></div><div><h3>${title}</h3><div class="note">${note}</div></div></div>`;
const use=(name,x,y,s,c)=>`<use href="#i-${name}" x="${x}" y="${y}" width="${s}" height="${s}" style="color:var(--${c})"/>`;
const box=(x,y,w,h,fill,stroke)=>`<rect x="${x}" y="${y}" width="${w}" height="${h}" rx="12" fill="var(--${fill})" stroke="var(--${stroke})"/>`;
const arrow=(x1,y1,x2,y2)=>`<path d="M${x1},${y1} L${x2},${y2}" stroke="var(--arrow)" stroke-width="2" marker-end="url(#arr)"/>`;

const KEYS=(s,x,y,c)=>[...s].map((k,i)=>`<rect x="${x+i*34}" y="${y}" width="28" height="30" rx="6" fill="var(--soft)" stroke="var(--${c||'line'})"/><text class="mono" x="${x+i*34+14}" y="${y+20}" text-anchor="middle" style="fill:var(--text);font-size:14px;font-weight:700">${k}</text>`).join('');
const CARDS={
// Phím Telex → từng bước trên màn hình → chữ cuối; số bước lấy từ test no_jump_while_typing.
hero:()=>`<section style="background:linear-gradient(135deg,var(--red-soft),var(--amber-soft))">
  <h1>VnIme</h1>
  <div style="font-size:17px;color:var(--muted);margin-bottom:16px">Bộ gõ tiếng Việt Telex cho macOS. Engine Rust, không gạch chân, gõ đúng cả trong Chrome.</div>
  <svg class="ill" viewBox="0 0 910 190" role="img">
    <text class="t3" x="0" y="14">BẠN GÕ</text>
    ${KEYS('nguoiwf',0,28)}
    ${arrow(250,43,300,43)}
    <text class="t3" x="310" y="14">MÀN HÌNH, TỪNG PHÍM</text>
    ${['n','ng','ngu','nguo','nguoi','ngươi','người'].map((w,i)=>`<text x="${310+i*84}" y="49" style="fill:var(--${i===6?'red':'muted'});font-size:${i===6?22:16}px;font-weight:${i===6?800:500}">${w}</text>`).join('')}
    <text class="t3" x="0" y="104">TIẾNG ANH TỰ GIỮ NGUYÊN</text>
    ${[['user','user'],['github','github'],['ressearch','research'],['SDDT','SĐT']].map(([a,b],i)=>`${box(i*228,116,212,64,'soft','line')}<text class="mono" x="${i*228+16}" y="154" style="fill:var(--muted);font-size:14px">${a}</text>${arrow(i*228+100,149,i*228+128,149)}<text x="${i*228+136}" y="155" style="fill:var(--text);font-size:17px;font-weight:700">${b}</text>`).join('')}
  </svg>
  <div class="grid g4" style="margin-top:14px">
    <div class="stat"><div class="v" style="color:var(--red)">~1.000</div><div class="l">dòng code, đọc hết trong một buổi</div></div>
    <div class="stat"><div class="v">0</div><div class="l">dependency, không mạng, không log phím</div></div>
    <div class="stat"><div class="v">⌘⇧</div><div class="l">đổi Việt / Anh, chữ V / E trên menu bar</div></div>
    <div class="stat"><div class="v" style="color:var(--amber)">MIT</div><div class="l">dùng, sửa, chia sẻ thoải mái</div></div>
  </div>
</section>`,

features:()=>{const f=[
  ['key','red','Gõ dấu tự do',['Dấu đặt ở cuối từ cũng được: <code>nguoiwf</code> → người','Kiểu mới: hoà, khoẻ, thuỷ','<code>z</code> xoá dấu, gõ lặp để hoàn tác']],
  ['chat','blue','Tiếng Anh tự giữ nguyên',['<code>user</code>, <code>class</code>, <code>github</code> không bị biến','<code>ressearch</code> → research','Hỏi từ điển macOS để giữ <code>session</code>, <code>error</code>']],
  ['window','teal','Không gạch chân',['Chữ ghi thẳng vào văn bản','Chỉ viết lại phần đuôi vừa đổi','Tránh gạch chân màu nhấn của macOS 26']],
  ['puzzle','violet','Chạy đúng chỗ khó',['Thanh địa chỉ Chrome có gợi ý','Ô chat Slack, Messenger vừa gửi','Terminal: tự dùng chế độ an toàn']],
  ['queue','amber','Viết tắt quen tay',['<code>SDDT</code> → SĐT, <code>ddc</code> → đc','<code>KQHDDKD</code> → KQHĐKD','Viết hoa giữ đúng như gõ']],
  ['gauge','green','Đổi Việt / Anh nhanh',['Nhấn <kbd>⌘⇧</kbd> rồi thả, có tiếng báo','Menu bar: <b style="color:var(--red)">V</b> Việt · E Anh · A bàn phím khác','Click trái đổi, click phải mở menu']],
];return `<section>
  ${head('puzzle','red','Có gì','')}
  <div class="grid g3">${f.map(([i,c,t,rows])=>`<div class="sc">${ic(i,c)}<h3>${t}</h3><ul>${rows.map(r=>`<li>${r}</li>`).join('')}</ul></div>`).join('')}</div>
</section>`;},

install:()=>`<section>
  ${head('rocket','teal','Cài trong 4 bước','macOS 13 trở lên. Bản tải sẵn cho Apple silicon.')}
  <div class="grid g4">
    <div class="sc"><span class="num">1</span>${ic('download','blue')}<h3>Lấy app</h3><ul><li>Tải zip ở <b>Releases</b></li><li>hoặc tự build: <code>./build.sh install</code></li></ul></div>
    <div class="sc"><span class="num">2</span>${ic('folder','violet')}<h3>Chép vào</h3><ul><li><code>~/Library/Input Methods/</code></li><li>bỏ cờ cách ly (xem bên dưới)</li></ul></div>
    <div class="sc you"><span class="num">3</span>${ic('key','amber')}<h3>Thêm nguồn nhập</h3><ul><li>System Settings → Keyboard → Input Sources</li><li><b>+</b> → Vietnamese → <b>VnIme Telex</b></li></ul></div>
    <div class="sc"><span class="num">4</span>${ic('chat','teal')}<h3>Gõ thôi</h3><ul><li>Chọn VnIme trên menu bar</li><li><kbd>⌘⇧</kbd> để đổi Việt / Anh</li></ul></div>
  </div>
</section>`,

// Vì sao không dùng marked text: hai đường đi của cùng một từ.
how:()=>`<section>
  ${head('chip','blue','Bên trong','Engine Rust tính lại cả từ từ các phím gốc sau mỗi phím, nên xoá lùi không bao giờ lệch.')}
  <svg class="ill" viewBox="0 0 910 250" role="img">
    ${box(0,10,190,96,'soft','line')}${use('key',14,24,24,'amber')}<text class="t1" x="46" y="42">Phím Telex</text><text class="mono" x="14" y="72" style="fill:var(--muted)">t i e e n g s</text><text class="t2" x="14" y="92">chỉ chữ cái vào engine</text>
    ${arrow(190,58,236,58)}
    ${box(240,10,250,96,'red-soft','red')}${use('chip',254,24,24,'red')}<text class="t1" x="286" y="42">Engine Rust</text><text class="t2" x="254" y="68">tách phụ âm · vần · âm cuối</text><text class="t2" x="254" y="88">sai vần ⇒ trả lại phím gốc</text>
    ${arrow(490,58,536,58)}
    ${box(540,10,370,96,'soft','line')}${use('window',554,24,24,'teal')}<text class="t1" x="586" y="42">InputMethodKit (Swift)</text><text class="t2" x="554" y="68">chỉ viết lại phần đuôi vừa đổi</text><text class="t2" x="554" y="88">đọc lại văn bản để chắc đúng chỗ</text>
    <path d="M725,106 L725,140" stroke="var(--arrow)" stroke-width="2" stroke-dasharray="4 4"/>
    <path d="M500,140 L860,140" stroke="var(--arrow)" stroke-width="2" stroke-dasharray="4 4"/>
    ${arrow(500,140,500,160)}${arrow(860,140,860,160)}
    ${box(330,164,340,82,'teal-soft','teal')}<text class="t1" x="346" y="190">App thường: ghi thẳng</text><text x="346" y="222" style="fill:var(--text);font-size:20px;font-weight:700">tiếng</text><text class="t2" x="420" y="221">không gạch chân</text>
    ${box(690,164,220,82,'soft','line')}<text class="t1" x="706" y="190">Terminal: marked text</text><text x="706" y="222" style="fill:var(--text);font-size:20px;font-weight:700;text-decoration:underline">tiếng</text>
    ${box(0,140,300,106,'amber-soft','amber')}${use('shield',14,154,22,'amber')}<text class="t1" x="44" y="171">Riêng tư</text><text class="t2" x="14" y="198">không code mạng, không ghi file</text><text class="t2" x="14" y="218">chỉ giữ phím của từ đang gõ</text><text class="t2" x="14" y="236">xong từ là xoá</text>
  </svg>
</section>`,
};

function chrome(){
  for(const c of ['/Applications/Google Chrome.app/Contents/MacOS/Google Chrome','/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge','/usr/bin/google-chrome','/usr/bin/chromium'])if(fs.existsSync(c))return c;
  throw new Error('Google Chrome or Edge is required');
}
const TRIM=`import sys
from PIL import Image
im=Image.open(sys.argv[1]).convert("RGB");w,h=im.size;px=im.load();bg=px[w-2,h-2]
b=h
while b>1 and all(px[x,b-1]==bg for x in range(0,w,5)):b-=1
im.crop((0,0,w,min(h,b+16))).save(sys.argv[1],optimize=True)`;

const root=path.join(__dirname,'..','..');const out=path.join(root,'docs','images');
const tmp=fs.mkdtempSync(path.join(os.tmpdir(),'devhub-cards-'));const exe=chrome();
for(const name of (process.argv.slice(2).length?process.argv.slice(2):Object.keys(CARDS)))for(const theme of ['light','dark']){
  const html=path.join(tmp,`${name}-${theme}.html`);
  fs.writeFileSync(html,`<!doctype html><html${theme==='dark'?' class="dark"':''}><head><meta charset="utf-8"><style>${CSS}</style></head><body>${DEFS}${CARDS[name]()}</body></html>`);
  const png=path.join(out,`card-${name}-${theme}.png`);
  execFileSync(exe,['--headless=new','--disable-gpu','--hide-scrollbars','--force-device-scale-factor=2','--window-size=976,1400','--screenshot='+png,'file://'+html],{stdio:'ignore',timeout:60000});
  execFileSync('python3',['-c',TRIM,png]);console.log(path.relative(root,png));
}
fs.rmSync(tmp,{recursive:true,force:true});
