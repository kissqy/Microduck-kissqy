import {configureShopping} from './build-shopping-route.js?v=20261213-boards';

const storageKey='microduck-build-v1';
const money=cents=>'¥'+(cents/100).toLocaleString('zh-CN',{minimumFractionDigits:2,maximumFractionDigits:2});
function readState(){
 try{
  const value=JSON.parse(localStorage.getItem(storageKey)||'null');
  if(value&&typeof value==='object'&&!Array.isArray(value))return value;
 }catch{}
 return {};
}
let saved=readState();
let prepared=new Set(Array.isArray(saved.prepared)?saved.prepared.filter(id=>typeof id==='string'):[]);
const save=()=>{try{localStorage.setItem(storageKey,JSON.stringify({...readState(),prepared:[...prepared]}));}catch{}};

if(document.getElementById('prepared-count')){
 try{
  const response=await fetch(new URL('./data.json',import.meta.url),{cache:'no-cache'});
  if(!response.ok)throw new Error('Price data unavailable');
  const data=await response.json();
  function update(){
   const shopping=configureShopping(data,prepared);
   const requiredIds=new Set(shopping.required.map(item=>item.id));
   const done=new Set([...prepared].filter(id=>requiredIds.has(id)));
   document.querySelectorAll('[data-prepared]').forEach(input=>{
    input.checked=done.has(input.dataset.prepared);
    input.disabled=shopping.included.has(input.dataset.prepared);
    input.closest('tr')?.classList.toggle('included-row',input.disabled);
    input.closest('tr')?.classList.toggle('prepared-row',input.checked);
   });
   document.querySelectorAll('[data-base-total]').forEach(element=>element.textContent=money(shopping.total));
   const pricedCount=document.querySelector('[data-priced-count]');
   if(pricedCount)pricedCount.textContent=shopping.priced.length;
   document.querySelectorAll('[data-group-total]').forEach(element=>{
    const group=element.dataset.groupTotal;
    const cents=shopping.priced.filter(item=>item.group===group).reduce((sum,item)=>sum+item.subtotalCents,0);
    element.textContent=money(cents);
   });
   document.getElementById('prepared-count').textContent=done.size+' / '+shopping.required.length+' 项已备齐';
   const bar=document.getElementById('prepared-bar');if(bar)bar.style.width=(done.size/shopping.required.length*100)+'%';
   const left=shopping.priced.filter(item=>!done.has(item.id)).reduce((sum,item)=>sum+item.subtotalCents,0);
   const total=document.getElementById('remaining-total');if(total)total.textContent=money(left);
  }
  document.querySelectorAll('[data-prepared]').forEach(input=>input.addEventListener('change',()=>{
   if(input.checked)prepared.add(input.dataset.prepared);else prepared.delete(input.dataset.prepared);
   save();update();
  }));
  document.getElementById('reset-prepared')?.addEventListener('click',()=>{prepared.clear();save();update();});
  const refresh=()=>{const value=readState();prepared=new Set(Array.isArray(value.prepared)?value.prepared.filter(id=>typeof id==='string'):[]);update();};
  window.addEventListener('pageshow',event=>{if(event.persisted)refresh();});
  window.addEventListener('storage',event=>{if(event.key===storageKey)refresh();});
  update();
 }catch{
  const count=document.getElementById('prepared-count');if(count)count.textContent='采购清单已显示；勾选进度暂不可用，刷新后重试。';
 }
}
document.getElementById('print-list')?.addEventListener('click',()=>window.print());


