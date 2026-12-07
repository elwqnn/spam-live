import { INKS, colors, rgb, type Palette, type Rgb } from './palette.js';

const VERTEX = 'attribute vec2 a;void main(){gl_Position=vec4(a,0.,1.);}';

export const FIELD = `precision highp float;
uniform vec3 plum;
uniform vec3 terra;
uniform vec3 straw;
uniform vec3 slate;
uniform vec3 moss;
float h(vec2 p){return fract(sin(dot(p,vec2(127.1,311.7)))*43758.5453);}
float n(vec2 p){vec2 i=floor(p);vec2 f=fract(p);vec2 u=f*f*(3.-2.*f);
  return mix(mix(h(i),h(i+vec2(1.,0.)),u.x),mix(h(i+vec2(0.,1.)),h(i+vec2(1.,1.)),u.x),u.y);}
float fbm(vec2 p){float v=0.;float a=.5;for(int k=0;k<5;k++){v+=a*n(p);p=p*2.03+vec2(1.7,9.2);a*=.5;}return v;}
float warp(vec2 p,float t,out vec2 q,out vec2 w){
  float T=t*.035;
  q=vec2(fbm(p+vec2(0.,T)),fbm(p+vec2(5.2,1.3)-T));
  w=vec2(fbm(p+2.8*q+vec2(1.7,9.2)+T*1.3),fbm(p+2.8*q+vec2(8.3,2.8)-T));
  return fbm(p+3.2*w);
}
vec3 field(vec2 p,float t,out float f){
  vec2 q;vec2 w;
  f=warp(p,t,q,w);
  vec3 col=mix(plum,terra,smoothstep(.25,.75,f));
  col=mix(col,straw,smoothstep(.55,.95,w.y)*.75);
  col=mix(col,slate,smoothstep(.45,.9,q.x)*.55);
  col=mix(col,moss,smoothstep(.6,.95,q.y*w.x*1.6)*.35);
  return col*(.78+.3*f);
}
`;

const SCALE = 360;
const RELIEF = 320;
const INK = 280;

const KIT = `#extension GL_OES_standard_derivatives : enable
${FIELD}uniform vec2 origin;
uniform vec2 size;
uniform float ratio;
uniform float time;
uniform float weight;
uniform float cell;
uniform float levels;
uniform float gray;
uniform float moire;
uniform vec2 seed;
uniform vec3 side;
uniform float zone;
uniform vec3 ink;
uniform sampler2D image;
uniform float aspect;
float clear(vec2 px,float f){
  if(side.z>.5)return 1.;
  float x=dot(px/size,abs(side.xy));
  if(side.x+side.y<0.)x=1.-x;
  return smoothstep(zone+.1,zone+.48,x+(f-.5)*.3);
}
float luma(vec3 k){return dot(k,vec3(.299,.587,.114));}
float lit(vec2 px){
  vec2 uv=size.x/size.y>aspect
    ?vec2(px.x/size.x,.5+(px.y-size.y*.5)*aspect/size.x)
    :vec2(.5+(px.x-size.x*.5)/(size.y*aspect),px.y/size.y);
  return luma(texture2D(image,uv).rgb);
}
float bayer(vec2 p){
  float v=0.;float k=16.;
  for(int j=0;j<3;j++){vec2 b=mod(p,2.);v+=(2.*abs(b.x-b.y)+b.y)*k;p=floor(p/2.);k/=4.;}
  return (v+.5)/64.;
}
float slope(float v){return max(length(vec2(dFdx(v),dFdy(v))),1e-4);}
float s2(vec2 p){vec2 i=floor(p);vec2 f=fract(p);vec2 u=f*f*f*(f*(f*6.-15.)+10.);
  return mix(mix(h(i),h(i+vec2(1.,0.)),u.x),mix(h(i+vec2(0.,1.)),h(i+vec2(1.,1.)),u.x),u.y);}
float soft(vec2 p){float v=.0625;float a=.5;for(int k=0;k<3;k++){v+=a*s2(p);p=p*2.03+vec2(1.7,9.2);a*=.5;}return v;}
float relief(vec2 p,float t,out vec2 q,out vec2 w){
  float T=t*.035;
  float A=1.4;
  q=vec2(soft(p+vec2(0.,T)),soft(p+vec2(5.2,1.3)-T));
  w=vec2(soft(p+A*q+vec2(1.7,9.2)+T*1.3),soft(p+A*q+vec2(8.3,2.8)-T));
  return (soft(p+A*1.15*w)-.5)*1.8+.5;
}
vec3 plate(vec2 q,vec2 w,float f){
  vec3 col=mix(plum,terra,smoothstep(.45,.51,w.x));
  col=mix(col,slate,smoothstep(.55,.61,q.x));
  col=mix(col,moss,smoothstep(.6,.66,q.y));
  col=mix(col,straw,smoothstep(.66,.72,w.y));
  return col*max(1.,.42/max(luma(col),.05));
}
`;

const LINES = `${KIT}
void main(){
  float f;
  vec3 col=field((origin+gl_FragCoord.xy/ratio)/${SCALE}.,time,f);
  float v=f*9.;
  float k=ratio*weight;
  float a=(1.-min(abs(fract(v-.5)-.5)/max(fwidth(v),1e-4)/max(k,1.),1.))*min(k,1.);
  gl_FragColor=vec4(mix(col,vec3(.5),gray)*a,a);
}`;

const DITHER = `${KIT}
void main(){
  vec2 k=floor(gl_FragCoord.xy);
  vec2 px=(k+.5)/ratio;
  vec2 q;vec2 v;
  float f=warp(px/${INK}.+seed,time,q,v);
  float b=bayer(k);
  float z=bayer(k.yx+vec2(3.,5.));
  float x=h(k+.5)-.5;
  float tone=smoothstep(.17,.88,f+smoothstep(.54,.8,v.y)*.16)*(levels-.2)*weight;
  float n=clamp(floor(tone+b+x*.2),0.,levels);
  vec3 mid=smoothstep(.5,.66,q.x)>z?slate:terra;
  mid=smoothstep(.55,.69,q.y)>z?moss:mid;
  float y=levels<1.5?1.:(n-1.)/(levels-1.);
  vec3 col=y<.5?mix(plum,mid,y*2.):mix(mid,straw,y*2.-1.);
  float keep=clear(px,f)>max(bayer(k+vec2(0.,4.))+x*.1,.004)?1.:0.;
  float on=n>.5?keep:0.;
  gl_FragColor=vec4(col*on,on);
}`;

const CONTOUR = `${KIT}
float height(vec2 px){vec2 q;vec2 z;return relief(px/${RELIEF}.+seed,time,q,z)*levels;}
float tick(vec2 px,float thick){
  vec2 mid=(floor(px/cell)+.5)*cell;
  float v=height(mid);
  vec2 g=vec2(height(mid+vec2(1.,0.)),height(mid+vec2(0.,1.)))-v;
  float fw=max(length(g),1e-4);
  vec2 up=g/fw;
  float top=floor(v/4.+.5)*4.;
  float dist=(top-v)/fw;
  if(abs(dist)>cell*.28)return 0.;
  vec2 foot=mid+up*dist;
  vec2 rel=px-foot;
  float fall=-dot(rel,up);
  float on=step(0.,fall)*step(fall,5.)*step(abs(height(foot)-top),fw);
  return on*clamp((thick*.5-abs(dot(rel,vec2(-up.y,up.x))))*ratio+.5,0.,1.);
}
void main(){
  vec2 px=gl_FragCoord.xy/ratio;
  vec2 q;vec2 z;
  float f=relief(px/${RELIEF}.+seed,time,q,z);
  float v=f*levels;
  float fw=slope(v);
  float k=clear(px,f);
  float near=abs(fract(v-.5)-.5)/fw;
  float index=mod(floor(v+.5),4.)<.5?1.:0.;
  float hair=max(weight*ratio,1.);
  float wide=hair*mix(1.,1.8,index)*k;
  float a=clamp(wide*.5-near+.5,0.,1.)*min(wide,1.)*mix(.55,1.,index);
  a*=mix(1.-smoothstep(.22,.4,fw),1.,index);
  if(cell>0.)a=max(a,tick(px,hair/ratio)*step(.6,k));
  gl_FragColor=vec4(mix(plate(q,z,f),ink,.1)*a,a);
}`;

const ENGRAVE = `${KIT}
float hatch(vec2 px,float angle,float bend,float thick){
  float v=(dot(px,vec2(-sin(angle),cos(angle)))+bend)/cell;
  float fw=slope(v);
  return clamp((thick*.5-abs(fract(v)-.5))/fw+.5,0.,1.)*min(thick/fw,1.);
}
void main(){
  vec2 px=gl_FragCoord.xy/ratio;
  vec2 q;vec2 z;
  float f=relief(px/${RELIEF}.+seed,time,q,z);
  float k=clear(px,f)*weight;
  float dark=1.-smoothstep(.14,.82,f);
  float thick=.12+.46*dark*dark;
  float cross=smoothstep(.55,1.,dark)*.32;
  float bend=(f-.5)*13.;
  vec3 col=plate(q,z,f);
  if(aspect>0.){
    float tone=pow(lit(px),.75);
    float blur=(lit(px+vec2(4.,0.))+lit(px-vec2(4.,0.))+lit(px+vec2(0.,4.))+lit(px-vec2(0.,4.)))*.25;
    thick=smoothstep(.1,.95,tone)*.92;
    cross=smoothstep(.62,.95,tone)*.45;
    bend=blur*2.6+(f-.5)*4.;
    col=mix(terra,straw,smoothstep(.45,.85,tone));
  }
  float one=hatch(px,-.32,bend*cell,thick*k);
  float two=levels>1.5?hatch(px,.9,-bend*cell*.6,cross*k):0.;
  float on=max(one,two);
  gl_FragColor=vec4(mix(col,ink,.15)*on,on);
}`;

const HALFTONE = `${KIT}
float dots(vec2 px,float angle,float lo,float hi){
  mat2 turn=mat2(cos(angle),sin(angle),-sin(angle),cos(angle));
  vec2 at=turn*px/cell;
  vec2 mid=((floor(at)+.5)*cell)*turn;
  float tone;
  if(aspect>0.)tone=pow(mix(lit(mid),lit(px),.6),.8);
  else{vec2 q;vec2 v;tone=smoothstep(.2,.95,warp(mid/${INK}.+seed,time,q,v));}
  tone=smoothstep(lo,hi,tone)*clear(mid,.5)*weight;
  vec2 wave=cos(6.28318*(at-.5));
  float spot=.5-.25*(wave.x+wave.y);
  return clamp((tone-spot)/slope(spot)+.5,0.,1.)*step(.02,tone);
}
void main(){
  vec2 px=gl_FragCoord.xy/ratio;
  float one=dots(px,.26,.06,.78);
  float two=levels>1.5?dots(px-vec2(1.,-1.),1.31,.42,1.):0.;
  float on=max(one,two);
  gl_FragColor=vec4(mix(terra,straw,two)*on,on);
}`;

const BLUEPRINT = `${KIT}
float hair(){return max(1.,floor(weight*ratio+.5))/ratio;}
float bar(float x,float pitch){return step(mod(x,pitch),hair()-.5/ratio);}
float ruler(float along,float away){
  return bar(along,cell)*step(away,mix(mix(3.,6.,bar(along,cell*4.)),10.,bar(along,cell*8.)));
}
float cross(vec2 p,float arm){
  vec2 k=abs(p-hair()*.5);
  return max(step(k.x,hair()*.5)*step(k.y,arm),step(k.y,hair()*.5)*step(k.x,arm));
}
float ring(vec2 p,float arm){return clamp((hair()*.5-abs(length(p-hair()*.5)-arm))*ratio+.5,0.,1.);}
float comb(float x,float pitch,float thick){
  return clamp((thick*.5-abs(fract(x/pitch)-.5)*pitch)*ratio+.5,0.,1.)*min(thick*ratio,1.);
}
void main(){
  vec2 px=gl_FragCoord.xy/ratio;
  vec2 q;vec2 z;
  if(moire>.5){
    float f=relief(px/${RELIEF}.+seed,time,q,z);
    float k=clear(px,f);
    float one=comb(dot(px,vec2(.7071)),cell*.75,cell*.2*k);
    float two=comb(dot(px-size*.5,vec2(cos(.83),sin(.83)))+(f-.5)*cell*5.,cell*.75,cell*.2*k);
    vec3 col=mix(ink,plate(q,z,f),two);
    float a=max(max(one*.11,two*.2),one*two*.6);
    gl_FragColor=vec4(col*a,a);
    return;
  }
  float last=1./ratio;
  vec2 at=vec2(px.x,size.y-px.y)-.5*last;
  float major=cell*8.;
  vec2 box=(floor(at/cell)+.5)*cell;
  box.y=size.y-box.y;
  float f=relief(box/${RELIEF}.+seed,time,q,z);
  float open=step(.5,clear(box,f));
  float pitch=levels>1.5&&f>.72?cell*.5:cell;
  float diag=clamp(.5+(.5-abs(fract((at.x+at.y)/pitch)-.5)*pitch*.7071)*ratio,0.,1.);
  float a=levels>.5&&f>.56?diag*.5*open:0.;
  vec3 col=plate(q,z,f);
  float grid=max(max(bar(at.x,cell),bar(at.y,cell))*.06*open,max(bar(at.x,major),bar(at.y,major))*.12);
  col=mix(col,ink,grid/max(grid+a,.001));a=max(a,grid);
  vec2 id=floor((at+major*.5)/major);
  vec2 near=at-id*major;
  open=step(.5,clear(vec2(id.x,-id.y)*major+vec2(0.,size.y),.5));
  float target=step(mod(id.x+2.,4.)+mod(id.y+2.,4.),.5)*open;
  float mark=cross(near,4.+target*6.)*.6*open;
  mark=max(mark,.5*max(max(ruler(at.x,at.y),ruler(at.x,size.y-at.y-last)),max(ruler(at.y,at.x),ruler(at.y,size.x-at.x-last))));
  col=mix(col,ink,step(a,mark));a=max(a,mark);
  float under=target*ring(near-1.,6.);
  float over=target*ring(near,6.);
  col=mix(mix(col,slate,under),terra,over);
  a=max(a,max(under,over)*.9);
  gl_FragColor=vec4(col*a,a);
}`;

export const FRAGMENTS = {
	lines: LINES,
	dither: DITHER,
	contour: CONTOUR,
	engrave: ENGRAVE,
	halftone: HALFTONE,
	blueprint: BLUEPRINT
};

export type Kind = keyof typeof FRAGMENTS;

export function program(gl: WebGLRenderingContext, source: string) {
	const program = gl.createProgram();
	for (const [type, text] of [
		[gl.VERTEX_SHADER, VERTEX],
		[gl.FRAGMENT_SHADER, source]
	] as const) {
		const part = gl.createShader(type);
		if (!part) return null;
		gl.shaderSource(part, text);
		gl.compileShader(part);
		gl.attachShader(program, part);
	}
	gl.bindAttribLocation(program, 0, 'a');
	gl.linkProgram(program);
	if (!gl.getProgramParameter(program, gl.LINK_STATUS)) return null;
	gl.useProgram(program);
	gl.bindBuffer(gl.ARRAY_BUFFER, gl.createBuffer());
	gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1, -1, 3, -1, -1, 3]), gl.STATIC_DRAW);
	gl.enableVertexAttribArray(0);
	gl.vertexAttribPointer(0, 2, gl.FLOAT, false, 0, 0);
	const inks = palette('brand');
	INKS.forEach((name, i) => gl.uniform3fv(gl.getUniformLocation(program, name), inks[i]));
	return program;
}

const palettes = new Map<string, Rgb[]>();

export const token = (name: string) =>
	rgb(getComputedStyle(document.documentElement).getPropertyValue(`--${name}`));

export function palette(name: Palette) {
	const key = String(name);
	let list = palettes.get(key);
	if (!list) palettes.set(key, (list = colors(name, token)));
	return list;
}
