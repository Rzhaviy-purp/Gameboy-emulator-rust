// Новогоднее оформление: гирлянда и снег, который ложится на кнопки и карточки.
(()=>{
  const get=()=>{try{return localStorage.getItem('snow')}catch{return null}};
  const month=new Date().getMonth(); // само включается в декабре и январе
  const calm=matchMedia('(prefers-reduced-motion: reduce)').matches;
  let on=get()===null?(month===11||month===0)&&!calm:get()==='1';

  const css=document.createElement('style');
  css.textContent=`
  body.xmas{background:radial-gradient(120% 80% at 50% 0,#1c2740,#12131c 70%) fixed}
  body.xmas #intro #demo,body.xmas #panel #add{background:#a8243a}
  body.xmas #panel .card{background:#242b3d;border:1px solid #ffffff14}
  body.xmas #panel .lang.on,body.xmas #panel .spd.on,body.xmas #panel .btn.on,body.xmas #panel #wideList button.on{background:#2f7d54}
  #garland{position:fixed;left:64px;right:64px;top:0;height:22px;display:flex;justify-content:space-around;pointer-events:none;z-index:14;border-top:2px solid #2d4a37}
  #garland i{width:8px;height:12px;margin-top:2px;border-radius:50% 50% 50% 50%/40% 40% 60% 60%;background:var(--c);box-shadow:0 0 10px 2px var(--c);animation:blink 2.4s ease-in-out infinite}
  @keyframes blink{50%{opacity:.35;box-shadow:none}}
  @media (prefers-reduced-motion:reduce){#garland i{animation:none}}
  #snow{position:fixed;inset:0;width:100%;height:100%;pointer-events:none;z-index:28}`;
  document.head.append(css);

  const garland=document.createElement('div');garland.id='garland';
  for(let i=0;i<14;i++){const l=document.createElement('i');l.style.setProperty('--c',['#ff5468','#ffd35a','#5adf8a','#5ab8ff'][i%4]);l.style.animationDelay=(i%4)*.6+'s';garland.append(l)}
  const canvas=document.createElement('canvas');canvas.id='snow';
  // у страницы есть общий стиль для canvas (экран игры), его здесь нужно отменить
  canvas.style.cssText='aspect-ratio:auto;background:none;border-radius:0;max-width:none;image-rendering:auto';
  const ctx=canvas.getContext('2d');

  const BIN=4, MAX=7;               // ширина столбика сугроба и предел высоты, px
  const piles=new WeakMap();
  const rnd=(a,b)=>a+Math.random()*(b-a);
  const flakes=Array.from({length:160},()=>({x:rnd(0,innerWidth),y:rnd(-innerHeight,innerHeight),r:rnd(1,2.8),v:rnd(.7,1.8),p:rnd(0,6)}));

  function targets(){
    const panel=document.getElementById('panel');
    const q=panel.classList.contains('open')?'#panel .card,#close':'#menu,#fs,#intro button,#pad b,.vol';
    return [...document.querySelectorAll(q)].map(el=>{
      const r=el.getBoundingClientRect();
      if(r.width<20||r.height<10)return null;
      const n=Math.ceil(r.width/BIN);
      let h=piles.get(el);if(!h||h.length!==n){h=new Float32Array(n);piles.set(el,h)}
      return {el,r,h};
    }).filter(Boolean);
  }
  // нажал на кнопку — снег с неё осыпался
  addEventListener('pointerdown',e=>{const el=e.target.closest?.('button,b');if(el)piles.get(el)?.fill(0)},true);

  let last=0,raf=0;
  function tick(now){
    raf=requestAnimationFrame(tick);
    if(now-last<33)return;          // 30 кадров/с, чтобы не мешать эмулятору
    last=now;
    const W=innerWidth,H=innerHeight;
    if(canvas.width!==W||canvas.height!==H){canvas.width=W;canvas.height=H}
    ctx.clearRect(0,0,W,H);
    const list=targets();
    const panelOpen=document.getElementById('panel').classList.contains('open');
    const game=panelOpen?null:document.getElementById('lcd').getBoundingClientRect(); // экран игры снегом не закрываем
    ctx.fillStyle='#eef4ff';
    for(const f of flakes){
      const old=f.y;
      f.y+=f.v*1.6;f.x+=Math.sin(now/900+f.p)*.5;
      let landed=false;
      for(const t of list){
        const i=Math.floor((f.x-t.r.left)/BIN);
        if(i<0||i>=t.h.length)continue;
        const top=t.r.top+2-t.h[i];
        if(old<top&&f.y>=top){
          for(const [k,a] of [[i-1,.5],[i,1],[i+1,.5]])if(k>=0&&k<t.h.length)t.h[k]=Math.min(MAX,t.h[k]+a*f.r*.5);
          landed=true;break;
        }
      }
      if(landed||f.y>H+5){f.y=rnd(-40,-5);f.x=rnd(0,W);continue}
      if(game&&f.x>game.left&&f.x<game.right&&f.y>game.top&&f.y<game.bottom)continue;
      ctx.globalAlpha=.45+f.r/6;ctx.beginPath();ctx.arc(f.x,f.y,f.r,0,7);ctx.fill();
    }
    ctx.globalAlpha=1;
    for(const {r,h} of list){
      // сугроб: плавная шапка по верхнему краю, отступая от скруглённых углов
      const edge=2;
      for(let i=edge;i<h.length-edge;i++){
        if(h[i]<.5)continue;
        ctx.beginPath();ctx.ellipse(r.left+i*BIN+BIN/2,r.top+2,BIN,h[i],0,Math.PI,0);ctx.fill();
      }
    }
  }

  const button=document.createElement('button');button.className='btn';button.type='button';button.style.marginTop='8px';
  function apply(){
    document.body.classList.toggle('xmas',on);
    button.classList.toggle('on',on);button.textContent='❄ Снег / Snow';
    cancelAnimationFrame(raf);
    if(on){document.body.append(garland,canvas);raf=requestAnimationFrame(tick)}else{garland.remove();canvas.remove()}
  }
  button.onclick=()=>{on=!on;try{localStorage.setItem('snow',on?'1':'0')}catch{}apply()};
  document.querySelector('#panel .card').append(button);
  apply();
})();
