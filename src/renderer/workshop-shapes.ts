import type { Bounds, NodeShape, Point } from '../types';

export type WorkshopPolygon = 'FlippedTriangle' | 'SlopedRectangle' | 'StackedProcess' | 'CollateHourglass' | 'ExtractTriangle' | 'LoopLimit';

export function isWorkshopPolygon(s: NodeShape | undefined): s is WorkshopPolygon {
  return s === 'FlippedTriangle' || s === 'SlopedRectangle' || s === 'StackedProcess'
    || s === 'CollateHourglass' || s === 'ExtractTriangle' || s === 'LoopLimit';
}

const stackStep = 7;
const stackSize = 2 * stackStep;
const tapeInset = 7;
const wave = 10;

export function processLayers({x,y,width,height}: Bounds): Bounds[] {
  return [2,1,0].map(n => ({
    x: x + n * stackStep, y: y + (2 - n) * stackStep,
    width: width - stackSize, height: height - stackSize,
  }));
}

export function workshopPolygon({x,y,width:w,height:h}: Bounds, shape: WorkshopPolygon): Point[] {
  const r=x+w,b=y+h,s=stackStep;
  const corners=shape==='FlippedTriangle' ? [[x,y],[r,y],[x+w/2,b]]
    : shape==='CollateHourglass' ? [[x,y],[r,y],[x,b],[r,b]]
    : shape==='ExtractTriangle' ? [[x+w/2,y],[r,b],[x,b]]
    : shape==='LoopLimit' ? [[x+.1*w,y],[r-.1*w,y],[r,y+.2*h],[r,b],[x,b],[x,y+.2*h]]
    : shape==='SlopedRectangle' ? [[x,y+.2*h],[r,y],[r,b],[x,b]]
    : [
      [x+2*s,y],[r,y],[r,b-2*s],[r-s,b-2*s],[r-s,b-s],[r-2*s,b-s],
      [r-2*s,b],[x,b],[x,y+2*s],[x+s,y+2*s],[x+s,y+s],[x+2*s,y+s],
    ];
  return corners.map(([x,y])=>({x,y}));
}

export function workshopCaption(bounds: Bounds, shape: NodeShape, center: Point): Point {
  switch(shape) {
    case 'FlippedTriangle':return {...center,y:bounds.y+bounds.height/4};
    case 'ExtractTriangle':return {...center,y:bounds.y+bounds.height*.75};
    case 'SlopedRectangle':return {...center,y:center.y+bounds.height*.05};
    case 'StackedProcess':return {x:center.x-stackStep,y:center.y+stackStep};
    default:return center;
  }
}

function tapeEdge(x: number, bounds: Bounds, baseline: number): number {
  const u=(x-bounds.x)/bounds.width;
  return baseline+3*wave*u*(1-u)*(1-2*u);
}

export function tapePort(bounds: Bounds, center: Point, boxPort: Point): Point {
  const {x,y,width,height}=bounds;
  const dx=boxPort.x-center.x,dy=boxPort.y-center.y;
  const at=(t:number)=>({x:center.x+dx*t,y:center.y+dy*t});
  const inside=(p:Point)=> p.x>=x-1e-7 && p.x<=x+width+1e-7
    && p.y>=tapeEdge(p.x,bounds,y+tapeInset) && p.y<=tapeEdge(p.x,bounds,y+height-tapeInset);
  if(inside(boxPort))return boxPort;
  let lo=0,hi=1;
  for(let i=0;i<30;i++){
    const t=(lo+hi)/2;
    if(inside(at(t)))lo=t;
    else hi=t;
  }
  return at((lo+hi)/2);
}

export function tapePath({x,y,width:w,height:h}: Bounds): string {
  const r=x+w,c1=x+w/3,c2=x+2*w/3,t=y+tapeInset,b=y+h-tapeInset;
  return ['M',x,t,'C',c1,t+wave,c2,t-wave,r,t,'V',b,'C',c2,b-wave,c1,b+wave,x,b,'Z'].join(' ');
}

