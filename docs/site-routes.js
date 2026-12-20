/* Compatibility only: removed documents go straight to their new owner. */
(function(root){'use strict';
 function legacyRoute(path,query='',hash=''){
  path=path.replace(/^\/+|\/+$/g,'');const id=hash.replace(/^#/,'');
  const lang=path.endsWith('/en.html')?'lang=en':'';
  let page,anchor,search=lang;
  if(/^(guides(?:\/(?:index|en)\.html)?|build(?:\/index\.html)?)$/.test(path)){
   page='index.html';anchor={build:'four-parts','project-overview':'why-us',contact:'community'}[id]||'';
   if(['faq','linux-ssh-askpass','gamepad-pairing'].includes(id)){page='build/start.html';anchor=id==='faq'?'help':id;}
   if(['download','downloads','console','mobile'].includes(id)){page='build/start.html';anchor=id==='mobile'?'mobile':'downloads';}
  }else if(/^compare(?:\/(?:index|en)\.html)?$/.test(path)){page='index.html';anchor=id==='compare'?'comparison':'why-us';}
  else if(path==='one-leg-balance.html'){page='index.html';anchor=id&&id!=='media-title'?id:'showcase';}
  else if(path==='assembly.html'){
   // Forward other fragments to the illustrated guide's bookmark handler.
   page=!id||id==='assembly-3d' ? 'build/model.html' : 'build/assembly.html';
   if(id==='wiring-guide')page='build/wiring.html';
   anchor=id||'assembly-3d';search=query.replace(/^\?/,'');
  }
  else if(path==='build/self-solder.html'||path==='build/budget.html'){
   page='build/shopping.html';const diy=path.includes('self-solder')||new URLSearchParams(query).get('boards')==='diy';
   anchor=diy?(['pcbs','materials','tools','finish'].includes(id)?'self-'+id:'self-solder'):id;
  }else if(path==='console-guide.html'){page='build/start.html';anchor=id||'downloads';}
  else if(/^console-(?:bate|v302|v313|v315)(?:\/(?:index|en)\.html)?$/.test(path)){
   const isWiring=['numbering','hardware-tests','numbering-power-modes','hardware-power-modes'].includes(id);
   page=isWiring?'build/wiring.html':'build/start.html';anchor=isWiring?id:'downloads';
  }else if(/^guide-views\/(connection|calibration|firmware|pad)\.html$/.test(path)){
   page='build/start.html';anchor={connection:'connect',calibration:'calibration',firmware:'firmware',pad:'control'}[path.split('/')[1].split('.')[0]];
  }else if(/^training(?:\/index\.html)?$/.test(path)){page='build/advanced.html';anchor='training-console';}
  else return null;
  return page+(search?'?'+search:'')+(anchor?'#'+anchor:'');
 }
 if(typeof module==='object'&&module.exports)module.exports=legacyRoute;
 else root.MicroduckLegacyRoute=legacyRoute;
})(typeof window==='undefined'?{}:window);
