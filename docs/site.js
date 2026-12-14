// Static download URLs work even when GitHub's API is unavailable.
const repo = 'SSHVPN-Connect/sshvpn-client';
async function version() {
  const response = await fetch('https://api.github.com/repos/' + repo + '/releases/latest', {credentials:'omit'});
  if (!response.ok) return;
  const release = await response.json();
  if (!/^v\d+\.\d+\.\d+$/.test(release.tag_name)) return;
  document.querySelector('#version').textContent = release.tag_name;
  for (const [platform, files] of Object.entries({
    win:['ssh-tunnel-windows-x64.exe','ssh-tunnel-setup-x64.exe'],
    mac:['ssh-tunnel-macos-arm64.pkg']
  })) {
    const link = document.querySelector('#' + platform);
    const file = files.find(name => release.assets.some(a => a.name === name && a.state === 'uploaded'));
    const path = 'https://github.com/' + repo + '/releases/';
    link.href = file ? path + 'download/' + release.tag_name + '/' + file : path + 'latest';
  }
}
version().catch(() => {});
const canvas = document.querySelector('canvas');
function draw() {
  const w = canvas.clientWidth, h = canvas.clientHeight;
  const scale = Math.min(window.devicePixelRatio || 1, 2);
  canvas.width = w * scale; canvas.height = h * scale;
  const ctx = canvas.getContext('2d');
  ctx.scale(scale,scale);
  const mobile = w <= 890;
  const fade = ctx.createLinearGradient(0,0,mobile ? 0 : w,mobile ? h : 0);
  fade.addColorStop(0,'#0000');
  fade.addColorStop(mobile ? .36 : .23,'#0000');
  fade.addColorStop(mobile ? .55 : .47,'#000b');
  fade.addColorStop(1,'#000');
  ctx.lineWidth = .85;
  for(let n=0;n<106;n++){
    const t=n/105;
    ctx.strokeStyle=n>82 ? 'rgba(255,215,120,'+(.12+.46*t*t)+')' : 'rgba(90,219,251,'+(.16+.48*Math.pow(Math.sin(t*9),2))+')';
    ctx.beginPath();
    if(mobile){
      ctx.moveTo(-.12*w,h*(.45+t*.28));
      ctx.bezierCurveTo(w*.37,h*(.64+t*.55),w*.63,h*(1.13-t*.66),1.12*w,h*(.62-t*.22));
    } else {
      ctx.moveTo(.12*w,h*(1.14-t*.44));
      ctx.bezierCurveTo(.47*w,h*(.7+t*.74),.54*w,h*(1.23-t*.31),.71*w,h*(.22-t*.33));
      ctx.bezierCurveTo(.84*w,h*(-.55+t*.12),.99*w,h*(.1+t*.77),1.14*w,h*(.1+t*.72));
    }
    ctx.stroke();
  }
  ctx.globalCompositeOperation='destination-in';
  ctx.fillStyle=fade;ctx.fillRect(0,0,w,h);
}
draw();
window.addEventListener('resize',draw);
function showMacInfo(){
  if(location.hash==='#macos') document.querySelector('#macos').open=true;
}
showMacInfo();
window.addEventListener('hashchange',showMacInfo);
const menu = document.querySelector('.menu');
document.addEventListener('click', event => {
  if (!menu.contains(event.target) || event.target.closest('a')) menu.open=false;
});
document.addEventListener('keydown', event => {
  if(event.key==='Escape' && menu.open){
    menu.open=false;
    menu.querySelector('summary').focus();
  }
});

const figure=document.querySelector('figure');
const preview=document.querySelector('#preview');
if (typeof preview.showModal === 'function') {
  const hint=document.documentElement.lang==='ru'?'Увеличить изображение':'Enlarge preview';
  figure.dataset.zoom=hint;
  figure.tabIndex=0;
  figure.setAttribute('role','button');
  figure.setAttribute('aria-haspopup','dialog');
  figure.setAttribute('aria-label',hint+' · SSH Tunnel');
  preview.querySelector('.zoom-content').append(figure.querySelector('.window').cloneNode(true));
  figure.addEventListener('click',()=>{
    preview.showModal();
    preview.querySelector('.zoom-scroll').scrollTo(0,0);
  });
  figure.addEventListener('keydown',event=>{
    if(event.key==='Enter'||event.key===' '){event.preventDefault();figure.click();}
  });
  preview.addEventListener('click',event=>{
    if(event.target===preview) preview.close();
  });
}
