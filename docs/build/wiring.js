import {COMPONENTS,CONNECTIONS,WIRING_NOTE} from '../assembly-components.js?v=20261130-zero1g';

const $=id=>document.getElementById(id);
$('wiring-note').textContent=WIRING_NOTE;
$('connection-list').replaceChildren(...CONNECTIONS.map(item=>{
  const card=document.createElement('article');card.className='connection-card';
  const title=document.createElement('h3');title.textContent=item.label;
  card.append(title);
  if(item.signals){
    const table=document.createElement('table');table.className='signal-table';
    const caption=document.createElement('caption');caption.textContent='按信号名对应，不按线色猜';table.append(caption);
    const head=document.createElement('tr');
    [COMPONENTS[item.from]?.shortLabel||'电池',COMPONENTS[item.to]?.shortLabel||item.to].forEach(label=>{const cell=document.createElement('th');cell.scope='col';cell.textContent=label;head.append(cell);});
    const thead=document.createElement('thead');thead.append(head);table.append(thead);
    const tbody=document.createElement('tbody');item.signals.forEach(pair=>{const row=document.createElement('tr');pair.forEach(signal=>{const cell=document.createElement('td');cell.textContent=signal;row.append(cell);});tbody.append(row);});table.append(tbody);card.append(table);
  }
  const detail=document.createElement('p');detail.textContent=item.detail;
  const link=document.createElement('a');link.href=item.sourceUrl;link.target='_blank';link.rel='noopener noreferrer';link.textContent='核对接口说明 ↗';
  card.append(detail,link);
  if(item.sourceNote){const note=document.createElement('p');note.className='source-note';note.textContent=item.sourceNote;card.append(note);}return card;
}));
