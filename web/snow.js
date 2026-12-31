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

  const BIN=3, MAX=12;              // ширина столбика сугроба и предел высоты, px
  const piles=new WeakMap();
  const rnd=(a,b)=>a+Math.random()*(b-a);
<<<<<<< HEAD
  let shed=[];                      // осыпающиеся с кнопки частицы
  let targets=[];
=======
  const flakes=Array.from({length:160},()=>({x:rnd(0,innerWidth),y:rnd(-innerHeight,innerHeight),r:rnd(1,2.8),v:rnd(.7,1.8),p:rnd(0,6)}));
>>>>>>> a973c1afcad7cc2835ffa0a491dae850aa29c256

  const flakes=Array.from({length:160},()=>({x:0,y:0,r:0,v:0,p:0})).map(f=>respawn(f,true));

  // Форма верхнего края: для круглой кнопки это дуга, для прямоугольника с закруглением — угол.
  function surface(el,r){
    const cs=getComputedStyle(el);
    const rad=v=>Math.min(parseFloat(v)||0,r.width/2,r.height/2);
    const rl=rad(cs.borderTopLeftRadius), rr=rad(cs.borderTopRightRadius);
    return x=>{
      let off=0;
      const dl=x-r.left, dr=r.right-x;
      if(rl&&dl<rl){const d=rl-dl;off=Math.max(off,rl-Math.sqrt(Math.max(0,rl*rl-d*d)))}
      if(rr&&dr<rr){const d=rr-dr;off=Math.max(off,rr-Math.sqrt(Math.max(0,rr*rr-d*d)))}
      return r.top+off;
    };
  }

  function respawn(f,first=false){
    f.r=rnd(1,2.8);f.v=rnd(.7,1.8);f.p=rnd(0,6);
    const t=targets.length&&Math.random()<0.65?targets[Math.floor(Math.random()*targets.length)]:null;
    if(t){ // большая часть снега падает прямо на кнопки
      f.x=rnd(t.r.left+4,t.r.right-4);
      f.y=t.surf(f.x)-rnd(5,first?400:220);
    }else{
      f.x=rnd(0,innerWidth);
      f.y=first?rnd(-innerHeight,innerHeight):rnd(-40,-5);
    }
    return f;
  }

  function measure(){
    const q=document.getElementById('panel').classList.contains('open')?'#panel .card,#close':'#menu,#fs,#intro button,#pad b,.vol';
    targets=[...document.querySelectorAll(q)].map(el=>{
      const r=el.getBoundingClientRect();
      if(r.width<20||r.height<10)return null;
      const n=Math.ceil(r.width/BIN);
      let h=piles.get(el);if(!h||h.length!==n){h=new Float32Array(n);piles.set(el,h)}
      return {el,r,h,surf:surface(el,r)};
    }).filter(Boolean);
  }

  // Нажал на кнопку — снег не исчезает, а осыпается вниз, как с настоящей крыши.
  addEventListener('pointerdown',e=>{
    const el=e.target.closest?.('button,b');
    const t=el&&targets.find(t=>t.el===el);
    if(!t)return;
    for(let i=0;i<t.h.length;i++){
      if(t.h[i]<.5)continue;
      const x=t.r.left+(i+.5)*BIN, y=t.surf(x)-t.h[i]/2;
      for(let k=0;k<Math.ceil(t.h[i]/2);k++)
        shed.push({x:x+rnd(-1,1),y:y+rnd(-2,2),vx:rnd(-.35,.35),vy:rnd(-.6,.2),r:rnd(1,2.2)});
      t.h[i]=0;
    }
  },true);

  let last=0,raf=0;
  function tick(now){
    raf=requestAnimationFrame(tick);
    if(now-last<33)return;          // 30 кадров/с, чтобы не мешать эмулятору
    last=now;
    const W=innerWidth,H=innerHeight;
    if(canvas.width!==W||canvas.height!==H){canvas.width=W;canvas.height=H}
    ctx.clearRect(0,0,W,H);
    measure();
    const game=document.getElementById('panel').classList.contains('open')?null:document.getElementById('lcd').getBoundingClientRect();
    ctx.fillStyle='#eef4ff';

    for(const f of flakes){
      const old=f.y;
      f.y+=f.v*1.6;f.x+=Math.sin(now/900+f.p)*.5;
      let landed=false;
      for(const t of targets){
        if(f.x<t.r.left||f.x>t.r.right)continue;
        const i=Math.min(t.h.length-1,Math.floor((f.x-t.r.left)/BIN));
        const top=t.surf(f.x)-t.h[i];
        if(old<top&&f.y>=top){
          for(const [k,a] of [[i-1,.5],[i,1],[i+1,.5]])if(k>=0&&k<t.h.length)t.h[k]=Math.min(MAX,t.h[k]+a*f.r*.6);
          landed=true;break;
        }
      }
      if(landed||f.y>H+5){respawn(f);continue}
      if(game&&f.x>game.left&&f.x<game.right&&f.y>game.top&&f.y<game.bottom)continue;
      ctx.globalAlpha=.45+f.r/6;ctx.beginPath();ctx.arc(f.x,f.y,f.r,0,7);ctx.fill();
    }

    // сугробы: по каждой колонке высота сверху от кривой края
    ctx.globalAlpha=1;
    for(const t of targets){
      const {r,h}=t;
      const pts=[];
      for(let i=0;i<h.length;i++){
        const x=Math.min(r.right-1,r.left+(i+.5)*BIN);
        pts.push([x,t.surf(x)]);
      }
      let open=false;
      for(let i=0;i<h.length;i++){
        if(h[i]<.5&&!open)continue;
        if(!open){ctx.beginPath();ctx.moveTo(pts[i][0],pts[i][1]);open=true}
        ctx.lineTo(pts[i][0],pts[i][1]-h[i]);
      }
      if(open){
        for(let i=h.length-1;i>=0;i--){
          if(h[i]<.5&&i>0&&i<h.length-1&&!(h[i+1]>=.5||h[i-1]>=.5))continue;
          ctx.lineTo(pts[i][0],pts[i][1]);
        }
        ctx.closePath();ctx.fill();
      }
    }

    // осыпающийся снег
    shed=shed.filter(p=>{
      p.vy+=.18;p.x+=p.vx;p.y+=p.vy;
      if(p.y>H+10)return false;
      ctx.globalAlpha=.7;ctx.beginPath();ctx.arc(p.x,p.y,p.r,0,7);ctx.fill();
      return true;
    });
    ctx.globalAlpha=1;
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
