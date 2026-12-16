import type { Bounds, NodeShape, Point } from '../types';

export type DeviceShape = 'DelayCap' | 'DirectStorage' | 'LinedDisk' | 'CurvedDisplay' | 'StoredData';

export function isDeviceShape(shape: NodeShape | undefined): shape is DeviceShape {
  return shape === 'DelayCap' || shape === 'DirectStorage' || shape === 'LinedDisk' || shape === 'CurvedDisplay' || shape === 'StoredData';
}

const capRadius = (side: number) => (side / 2) / (2.5 + side / 50);
const diskLineGap = (height: number) => Math.min(12, height * .1);

export function deviceCaption(bounds: Bounds, shape: DeviceShape, center: Point): Point {
  if (shape === 'DirectStorage') return { x: center.x - capRadius(bounds.height) / 2, y: center.y };
  if (shape === 'LinedDisk') return { x: center.x, y: center.y + (capRadius(bounds.width) + diskLineGap(bounds.height)) / 2 };
  return center;
}

/** The same arcs describe the visible shape and its geometric edge ports. */
export function deviceGeometry({x,y,width:w,height:h}: Bounds, shape: DeviceShape) {
  const right=x+w, bottom=y+h;
  if(shape==='LinedDisk'){
    const rx=w/2, ry=capRadius(w), shoulder=y+ry, foot=bottom-ry;
    const outline=['M',x,shoulder,'A',rx,ry,0,0,1,right,shoulder,'V',foot,'A',rx,ry,0,0,1,x,foot,'Z'].join(' ');
    const seams=[shoulder,shoulder+diskLineGap(h)].map(y0=>['M',x,y0,'A',rx,ry,0,0,0,right,y0].join(' '));
    return { outline,seams };
  }
  if (shape === 'StoredData') {
    const rx = capRadius(h), ry = h / 2;
    const outline = ['M', x, y, 'H', right, 'A', rx, ry, 0, 0, 0, right, bottom,
      'H', x, 'A', rx, ry, 0, 0, 0, x, y, 'Z'].join(' ');
    return { outline, seams: [] };
  }
  if(shape==='DirectStorage'){
    const rx=capRadius(h), ry=h/2,left=x+rx,far=right-rx;
    const outline=['M',left,y,'H',far,'A',rx,ry,0,0,1,far,bottom,'H',left,'A',rx,ry,0,0,1,left,y,'Z'].join(' ');
    const seams=[['M',far,y,'A',rx,ry,0,0,0,far,bottom].join(' ')];
    return { outline,seams };
  }
  const r=h/2, shaft=right-r, point=shape==='CurvedDisplay'?x+h/4:x;
  const tip=shape==='CurvedDisplay'?['L',x,y+h/2]:[];
  const outline=['M',point,y,'H',shaft,'A',r,r,0,0,1,shaft,bottom,'H',point,...tip,'Z'].join(' ');
  return { outline,seams:[] };
}

function contains({x,y,width:w,height:h}:Bounds, shape:DeviceShape, p:Point): boolean {
  const dx=p.x-x-w/2, dy=p.y-y-h/2;
  const eps=1e-7;
  if(Math.abs(dx)>w/2+eps||Math.abs(dy)>h/2+eps)return false;
  if (shape === 'StoredData') {
    const v = Math.min(1, Math.abs(dy) / (h / 2));
    return Math.abs(dx) <= w / 2 - capRadius(h) * Math.sqrt(1 - v * v) + eps;
  }
  if(shape==='DirectStorage'){
    const r=capRadius(h), cap=Math.max(0,Math.abs(dx)-(w/2-r));
    return (cap/r)**2+(dy/(h/2))**2<=1+eps;
  }
  if(shape==='LinedDisk'){
    const r=capRadius(w), cap=Math.max(0,Math.abs(dy)-(h/2-r));
    return (cap/r)**2+(dx/(w/2))**2<=1+eps;
  }
  if(shape==='CurvedDisplay'&&p.x<x+Math.abs(dy)/2-eps)return false;
  const r=h/2, cap=Math.max(0,p.x-(x+w-r));
  return cap*cap+dy*dy<=r*r+eps;
}

export function devicePort(bounds:Bounds, shape:DeviceShape, center:Point, boxPort:Point):Point {
  if(contains(bounds,shape,boxPort))return boxPort;
  const dx=boxPort.x-center.x,dy=boxPort.y-center.y;
  const at=(t:number)=>({x:center.x+dx*t,y:center.y+dy*t});
  let lo=0,hi=1;
  for(let i=0;i<30;i++){
    const t=(lo+hi)/2;
    if(contains(bounds,shape,at(t)))lo=t;
    else hi=t;
  }
  return at((lo+hi)/2);
}

