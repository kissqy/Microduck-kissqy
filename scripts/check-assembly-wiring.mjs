// Read-only geometry regression; run: node scripts/check-assembly-wiring.mjs [--all]
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import * as T from '../docs/vendor/three.module.min.js?demo=20261013';
import {parseDuck} from '../docs/pose.js?demo=20261013';
import {DuckView} from '../docs/duck.js';
import {attachElectronics} from '../docs/assembly-electronics.js';
import {independentRayMesh} from './assembly-ray-audit.mjs';
const dir=new URL('../docs/',import.meta.url).pathname;
const buffer=readFileSync(dir+'assets/duck-visual.bin');
const stl=readFileSync(dir+'assets/assembly-battery-holder.stl');
const arrayBuffer=b=>b.buffer.slice(b.byteOffset,b.byteOffset+b.byteLength);
const element=()=>({style:{},hidden:false,attrs:{},listeners:{},setAttribute(k,v){this.attrs[k]=v;},addEventListener(k,v){this.listeners[k]=v;},removeEventListener(k){delete this.listeners[k];},remove(){},append(){},getContext(){return null;},getBoundingClientRect(){return{left:0,top:0,width:800,height:600};}});
const createdElements=[];
globalThis.document={createElement(){const node=element();createdElements.push(node);return node;}};
globalThis.window={matchMedia:()=>({matches:true})};
globalThis.fetch=async url=>{const path=new URL(url).pathname;assert(path.startsWith(dir+'assets/'));const data=readFileSync(path);return{ok:true,arrayBuffer:async()=>arrayBuffer(data),json:async()=>JSON.parse(data.toString())};};
const view=new DuckView();view.model=parseDuck(arrayBuffer(buffer));
view.geometry=view.model.meshes.map(m=>{const g=new T.BufferGeometry();g.setAttribute('position',new T.BufferAttribute(m.vertices,3));g.setAttribute('normal',new T.BufferAttribute(m.normals,3));g.setIndex(new T.BufferAttribute(m.indices,1));g.computeBoundingBox();g.computeBoundingSphere();return g;});
view.actual=view.build(false);view.actual.parts.forEach((mesh,index)=>{mesh.name='reference-part-'+index;});view.ghost=view.build(true);view.scene=new T.Scene();view.scene.add(view.actual.root,view.ghost.root);
view.container={...element(),clientWidth:800,clientHeight:600};view.renderer={domElement:element()};
view.camera=new T.PerspectiveCamera(37,4/3,.005,20);view.camera.up.set(0,0,1);
view.controls={target:new T.Vector3(0,0,.15),update(){view.camera.lookAt(this.target);view.camera.updateMatrixWorld(true);}};
view.pose(view.actual,Array(15).fill(0),[0,0,-1],0);view.view('front');
const rest=view.actual.parts.map(p=>p.position.clone());
const partRotations=view.actual.parts.map(p=>p.quaternion.clone());
const api=await attachElectronics(view,()=>{},{useWireCache:!process.argv.includes('--fresh-cache')});assert.equal(api.batteryHolder.error,null);assert(api.batteryHolder.mesh);
api.setWiringVisible(true);assert.equal(view.model.parts.length,64);assert.equal(api.explosion.count,34);
assert(!createdElements.some(node=>node.className==='servo-id-callout'),'duplicate small knee IDs remain');
for(const id of[13,23]){
 const decals=api.servos.get(id).decals;assert.equal(decals.length,2,'retain the original large case IDs');
 for(const decal of decals){assert.equal(decal.material.depthTest,false,'large knee ID must appear in front');assert.equal(decal.material.side,T.FrontSide,'avoid overlapping mirrored knee IDs');assert(decal.renderOrder>0);assert(new T.Vector3(0,1,0).applyQuaternion(decal.quaternion).z<-.999999,'knee ID must read upright on either case face');}
}
api.setServoIdsVisible(false);for(const id of[13,23])assert(api.servos.get(id).decals.every(decal=>!decal.visible));
api.setServoIdsVisible(true);for(const id of[13,23])assert(api.servos.get(id).decals.every(decal=>decal.visible));
// Physical-build regression: ankle sockets face the other leg in the zero
// pose; the tail stays above the shaft, without changing any part transform.
for(const [id,inwardY]of [[14,1],[24,-1]]){
 const detail=api.servos.get(id),servo=detail.group.parent;
 for(const port of Object.values(detail.ports)){
  const mouth=port.mouth.getWorldPosition(new T.Vector3());
  const exit=port.outward.getWorldPosition(new T.Vector3()).sub(mouth).normalize();
  assert(exit.y*inwardY>.999999,`ankle ${id}: socket faces away from the other leg`);
  assert(Math.abs(exit.x)<1e-6&&Math.abs(exit.z)<1e-6,`ankle ${id}: socket tilted off the shaft axis`);
 }
 const tail=detail.group.localToWorld(new T.Vector3(0,0,-.02)).sub(servo.getWorldPosition(new T.Vector3()));
 assert(tail.z>.0199,`ankle ${id}: case tail no longer upright`);
}
// In the duck's zero pose, the neck-yaw socket is on top and the head-roll
// socket faces the back. Check actual port geometry in duck coordinates,
// rather than assuming that their differently mounted local axes coincide.
for(const [id,index,direction]of [[32,7,new T.Vector3(0,0,1)],[33,8,new T.Vector3(-1,0,0)]]){
 const servo=view.actual.servos[index],center=servo.getWorldPosition(new T.Vector3());
 for(const port of Object.values(api.servos.get(id).ports)){
  const mouth=port.mouth.getWorldPosition(new T.Vector3());
  const exit=port.outward.getWorldPosition(new T.Vector3()).sub(mouth).normalize();
  assert(mouth.clone().sub(center).dot(direction)>.0089,`servo ${id}: socket on the wrong case face`);
  assert(exit.dot(direction)>.999999,`servo ${id}: socket exit faces the wrong direction`);
 }
}
const hat=api.components.get('hat'),zero=api.components.get('zero');
for(const [board,header]of [[hat,hat.ports.J4],[zero,zero.ports.gpio40]]){
 const center=board.group.getWorldPosition(new T.Vector3());
 assert(header.mouth.getWorldPosition(new T.Vector3()).z<center.z-.01,board.id+': paired header must be below the PCB centre');
 assert(new T.Vector3(0,0,1).transformDirection(board.group.matrixWorld).x<-.999999,board.id+': PCB front/back direction changed');
 assert(Math.abs(board.group.matrixWorld.determinant()-1)<1e-6,board.id+': PCB must retain rigid, unmirrored geometry');
}
const headerDirection=port=>port.outward.getWorldPosition(new T.Vector3()).sub(port.mouth.getWorldPosition(new T.Vector3())).normalize();
assert(headerDirection(hat.ports.J4).dot(headerDirection(zero.ports.gpio40))<-.999999,'paired header openings must face each other');
for(let i=0;i<40;i++)assert(hat.ports.J4.ordered[i].getWorldPosition(new T.Vector3()).distanceTo(zero.ports.gpio40.ordered[i].getWorldPosition(new T.Vector3()))<.002,'HAT/ZERO contact pair detached after turning the boards');
view.actual.parts.forEach((part,index)=>{
 assert(part.position.distanceTo(rest[index])<1e-12,`part ${index}: assembly changed its frozen position`);
 assert(part.quaternion.angleTo(partRotations[index])<1e-7,`part ${index}: assembly changed its frozen rotation`);
});
const hub=api.components.get('hub');view.actual.root.updateMatrixWorld(true);
for(const [id,index]of [[20,0],[10,10]]){
 const servo=view.actual.servos[index];
 const detail=api.servos.get(id);
 for(const port of Object.values(detail.ports)){
  const mouth=port.mouth.getWorldPosition(new T.Vector3());
  assert(mouth.z>servo.getWorldPosition(new T.Vector3()).z+.0089,`servo ${id}: socket not on top`);
  assert(port.outward.getWorldPosition(new T.Vector3()).sub(mouth).normalize().z>.999999,`servo ${id}: socket exit must face up`);
 }
 // Compare actual mouths in the assembled zero pose. Both legs use the
 // same physical routing even though their CAD port names are mirrored.
 const mouth = port => port.mouth.getWorldPosition(new T.Vector3());
 const hubLead = api.routes.find(r => r.id === `hub-${id}`);
 const hipLead = api.routes.find(r => r.id === `servo-${id}-${id+1}`);
 const upperLead = api.routes.find(r => r.id === `servo-${id+1}-${id+2}`);
 const lowerLead = api.routes.find(r => r.id === `servo-${id+2}-${id+3}`);
 const outwardSide = id === 20 ? 1 : -1;
 assert((mouth(hubLead.toPort).y - mouth(hipLead.fromPort).y) * outwardSide > .01, `servo ${id}: HUB lead must use the outer socket`);
 assert(mouth(upperLead.toPort).z - mouth(lowerLead.fromPort).z > .01, `servo ${id+2}: lead from ${id+1} must use the upper socket`);
 const a=servo.localToWorld(new T.Vector3(.013,.006,-.01)),b=servo.localToWorld(new T.Vector3(.013,.006,.01));
 assert(!independentRayMesh(a,b,servo),`servo ${id}: upper passive horn still present`);
 const lowerA=servo.localToWorld(new T.Vector3(-.013,.006,-.01)),lowerB=servo.localToWorld(new T.Vector3(-.013,.006,.01));
 assert(independentRayMesh(lowerA,lowerB,servo),`servo ${id}: lower output horn was removed`);
}

const hubForward=new T.Vector3(0,1,0).transformDirection(hub.group.matrixWorld);
assert(hubForward.x>.999,'HUB front/back mounting direction reversed');
const cap=hub.group.getObjectByName('HUB-C1-can');
assert(hub.group.worldToLocal(cap.getWorldPosition(new T.Vector3())).z<0,'HUB capacitor and four straight sockets must face down');

const {meshCollider}=await import('../docs/assembly-mesh-clearance.js');
// Surface clearance must detect thin walls and preserve real openings.
const panel=new T.Mesh(new T.BoxGeometry(.03,.03,.002));
const collider=meshCollider(panel.geometry);
assert(collider.hit(new T.Vector3(0,0,-.01),new T.Vector3(0,0,.01),.00055));
assert(collider.hit(new T.Vector3(0,0,.0013),new T.Vector3(.005,0,.0013),.00055));
assert(!collider.hit(new T.Vector3(.02,0,-.01),new T.Vector3(.02,0,.01),.00055));
const frameShape=new T.Shape();frameShape.moveTo(-.02,-.02);frameShape.lineTo(.02,-.02);frameShape.lineTo(.02,.02);frameShape.lineTo(-.02,.02);frameShape.closePath();
const opening=new T.Path();opening.absarc(0,0,.006,0,Math.PI*2,true);frameShape.holes.push(opening);
const hollow=meshCollider(new T.ExtrudeGeometry(frameShape,{depth:.002,bevelEnabled:false}));
assert(!hollow.hit(new T.Vector3(0,0,-.01),new T.Vector3(0,0,.01),.00055),'real cable opening was filled by a box');
assert(hollow.hit(new T.Vector3(.012,0,-.01),new T.Vector3(.012,0,.01),.00055),'printed frame wall was ignored');

const ids=[20,21,22,23,24,30,31,32,33,34,10,11,12,13,14];
const poses=[{name:'zero',joints:Array(15).fill(0)}];
view.setReference('home');poses.push({name:'home',joints:[...view.referenceJoints]});
if(process.argv.includes('--all'))for(let i=0;i<15;i++)for(const sign of[-1,1]){const joints=Array(15).fill(0);joints[i]=sign*Math.PI/18;poses.push({name:'servo'+ids[i]+(sign<0?'-10':'+10'),joints});}
poses.push({name:'zero-open-lid',joints:poses[0].joints,open:true},{name:'zero-exploded-open-lid',joints:poses[0].joints,open:true,exploded:true},{name:'home-exploded-open-lid',joints:poses[1].joints,open:true,exploded:true},{name:'zero-exploded',joints:Array(15).fill(0),exploded:true},{name:'home-exploded',joints:poses[1].joints,exploded:true},{name:'home-open-lid',joints:poses[1].joints,open:true});
if(process.argv.includes('--zero-only'))poses.splice(1);
const allMeshes=api.collisionMeshes;
const speakerHead=api.headClearance.speaker.parent;
const headUp=new T.Vector3(0,0,1).transformDirection(view.actual.root.matrixWorld).applyQuaternion(speakerHead.getWorldQuaternion(new T.Quaternion()).invert());
function axisExtent(mesh,axis){
 const box=mesh.geometry.boundingBox;let min=Infinity,max=-Infinity;
 for(const x of[box.min.x,box.max.x])for(const y of[box.min.y,box.max.y])for(const z of[box.min.z,box.max.z]){const d=new T.Vector3(x,y,z).applyMatrix4(mesh.matrixWorld).dot(axis);min=Math.min(min,d);max=Math.max(max,d);}
 return{min,max};
}
const raycaster=new T.Raycaster(),results=[],started=performance.now();
function assertAttached(){
 const root=view.actual.root;
 for(const route of api.routes)for(const conductor of route.conductors){
  assert(conductor.mesh.visible,`${route.id}/${conductor.signal}: hidden cable ${JSON.stringify(conductor.mesh.userData.routingError)}`);
  assert(!conductor.mesh.userData.routingError,route.id);
  const curve=conductor.mesh.geometry.parameters?.path;assert(curve,route.id+' has no actual tube');
  const actualStart=curve.getPoint(0).applyMatrix4(root.matrixWorld),actualEnd=curve.getPoint(1).applyMatrix4(root.matrixWorld);
  assert(actualStart.distanceTo(conductor.start.getWorldPosition(new T.Vector3()))<1e-8,route.id+' start detached');
  assert(actualEnd.distanceTo(conductor.end.getWorldPosition(new T.Vector3()))<1e-8,route.id+' end detached');
 }
}
function checkSegment(a,b,meshes,context){
 const length=a.distanceTo(b);if(length<1e-10)return;
 const segmentBounds=new T.Box3().setFromPoints([a,b]);raycaster.set(a,b.clone().sub(a).normalize());raycaster.near=1e-7;raycaster.far=length-1e-7;
 for(const obstacle of meshes){if(!segmentBounds.intersectsBox(obstacle.box))continue;
  const hit=independentRayMesh(a,b,obstacle.mesh);
  assert(!hit,`${context}: crosses ${obstacle.name} at ${hit?.toArray()}`);
 }
}
function assertLegCablesClear(pose) {
 for (const id of [10, 12, 20, 22]) {
  const incoming = api.routes.find(route => route.to === `servo${id}`);
  const outgoing = api.routes.find(route => route.from === `servo${id}`);
  for (const wire of incoming.conductors) {
   const {path, radius, tubularSegments} = wire.mesh.geometry.parameters;
   const points = path.getSpacedPoints(tubularSegments);
   for (const neighbor of outgoing.conductors) {
    const surface = meshCollider(neighbor.mesh.geometry);
    const touching = points.some((point, i) => i > 0 && surface.hit(points[i-1], point, radius));
    assert(!touching, `${pose}: ${wire.mesh.name} touches ${neighbor.mesh.name}`);
   }
  }
 }
}
for(const pose of poses){
 const began=performance.now();api.setExploded(false);api.setCoverOpen(false);view.referenceMode='measured';view.pose(view.actual,pose.joints,[0,0,-1],0);
 if(pose.open)api.setCoverOpen(true);if(pose.exploded)api.setExploded(true);api.update();view.actual.root.updateMatrixWorld(true);assertAttached();
 if(pose.name==='zero'||pose.name==='home')assertLegCablesClear(pose.name);
 const speaker=api.headClearance.speaker,head=speaker.parent;
 const axis=headUp.clone().applyQuaternion(head.getWorldQuaternion(new T.Quaternion()));
 assert(axisExtent(speaker,axis).min-axisExtent(view.actual.servos[8],axis).max>.0028,pose.name+': speaker clips the ID 33 case');
 if(pose.exploded){
  const bracket=view.actual.parts.find((_,index)=>view.model.parts[index].mesh===16),bracketBounds=new T.Box3().setFromObject(bracket);
  for(const mesh of[api.components.get('hat').group,api.components.get('zero').group,speaker])assert(!bracketBounds.intersectsBox(new T.Box3().setFromObject(mesh)),pose.name+': expanded neck bracket intersects head electronics');
 }
 const obstacles=allMeshes.map(mesh=>{mesh.material.side=T.DoubleSide;return{mesh,name:mesh.userData.hd1910Assembly?.id??api.explosion.printedParts.find(p=>p.mesh===mesh)?.name??mesh.name,box:mesh.geometry.boundingBox.clone().applyMatrix4(mesh.matrixWorld)};});
 let segments=0,cores=0;
 for(const route of api.routes){if(route.header)continue;
  for(const conductor of route.conductors){cores++;const curve=conductor.mesh.geometry.parameters.path;
   // Exact straight segments need one ray, regardless of length. Sample only
   // curved bends; resampling long lines thousands of times adds no coverage.
   const pieces=curve.curves||[curve],points=[pieces[0].getPoint(0)];
   for(const piece of pieces){const count=piece.isLineCurve3?1:Math.max(1,Math.ceil(piece.getLength()/.00035));for(let i=1;i<=count;i++)points.push(piece.getPoint(i/count));}
   for(let i=1;i<points.length;i++){const a=points[i-1].clone().applyMatrix4(view.actual.root.matrixWorld),b=points[i].clone().applyMatrix4(view.actual.root.matrixWorld);checkSegment(a,b,obstacles,pose.name+'/'+route.id+'/'+conductor.signal);segments++;}
   // Independent checks on the rendered TubeGeometry's six outer longitudinal
   // edges in the two common poses, not just the planner's sampled centreline.
   if(['zero','home'].includes(pose.name)){
    const positions=conductor.mesh.geometry.getAttribute('position'),radial=7;
    for(let i=radial;i<positions.count;i++)if(i%radial!==6){const a=new T.Vector3().fromBufferAttribute(positions,i-radial).applyMatrix4(conductor.mesh.matrixWorld),b=new T.Vector3().fromBufferAttribute(positions,i).applyMatrix4(conductor.mesh.matrixWorld);checkSegment(a,b,obstacles,pose.name+'/'+route.id+'/tube');segments++;}
   }
  }
 }
 assert.equal(cores,53);assert.equal(api.routes.find(r=>r.header).conductors.length,40);
 const imu=api.components.get('imu'),holder=api.batteryHolder.mesh;
 const boardRelative=holder.worldToLocal(imu.group.getWorldPosition(new T.Vector3()));
 const pinRelative=holder.worldToLocal(imu.ports.J1.pins.power.getWorldPosition(new T.Vector3()));
 const packRelative=holder.worldToLocal(api.batteryHolder.pack.group.getWorldPosition(new T.Vector3()));
 const screwRelative=holder.worldToLocal(api.batteryHolder.pickup.pins.power.getWorldPosition(new T.Vector3()));
 if(!results.length)globalThis.batteryMountReference={pack:packRelative.clone(),screw:screwRelative.clone()};
 assert(packRelative.distanceTo(globalThis.batteryMountReference.pack)<1e-8,'battery left holder during explosion');
 assert(screwRelative.distanceTo(globalThis.batteryMountReference.screw)<1e-8,'screw or power wire left holder during explosion');
 const batteryRoute=api.routes.find(r=>r.id==='battery-hub');
 for(const core of batteryRoute.conductors){
  assert.equal(core.start,api.batteryHolder.pickup.pins[core.signal]);
  assert.equal(core.end,api.components.get('hub').ports.CN1.pins[core.signal],'battery polarity must reach the matching HUB power terminal');
 }

 if(!results.length){globalThis.mountReference={board:boardRelative.clone(),pin:pinRelative.clone()};}
 assert(boardRelative.distanceTo(globalThis.mountReference.board)<1e-8,'IMU left battery mount');
 assert(pinRelative.distanceTo(globalThis.mountReference.pin)<1e-8,'IMU socket left battery mount');
 assert(pinRelative.z>boardRelative.z+.005,'IMU socket not at top');
 const roundedCores=api.routes.filter(r=>!r.header).reduce((n,r)=>n+r.conductors.filter(c=>c.mesh.geometry.parameters.path.curves?.some(piece=>piece.isQuadraticBezierCurve3)).length,0);
 assert(roundedCores>=30,'rounded cable bends missing from rendered paths');
 results.push({pose:pose.name,cores,roundedCores,cachedCores:api.routes.filter(r=>!r.header).reduce((n,r)=>n+r.conductors.filter(c=>c.mesh.userData.cached).length,0),bundledCores:api.routes.filter(r=>!r.header).reduce((n,r)=>n+r.conductors.filter(c=>c.mesh.userData.bundled).length,0),segments,unexemptedCrossings:0,timeMS:Math.round(performance.now()-began)});
 if(process.argv.includes('--generate-cache'))writeFileSync(dir+'assets/assembly-wire-cache.json',JSON.stringify(api.exportWireCache())+'\n');
 console.log(JSON.stringify(results.at(-1)));
}
if(process.argv.includes('--generate-cache'))writeFileSync(dir+'assets/assembly-wire-cache.json',JSON.stringify(api.exportWireCache())+'\n');
api.setExploded(false);api.setCoverOpen(false);view.setReference('zero');assertAttached();
const output={result:'PASS',poses:results.length,servoMeshes:15,printedMeshes:api.explosion.count,electronicsAndSocketCollisionMeshes:api.collisionMeshes.length-15-api.explosion.count,cores:53,headerContacts:40,segments:results.reduce((n,r)=>n+r.segments,0),crossings:0,IMU:'board and actual J1 contacts follow battery holder, including explosion/collapse',timeMS:Math.round(performance.now()-started),results};
if(process.env.ASSEMBLY_WIRING_REPORT)writeFileSync(process.env.ASSEMBLY_WIRING_REPORT,JSON.stringify(output,null,2)+'\n');
console.log(JSON.stringify(output));api.dispose();
