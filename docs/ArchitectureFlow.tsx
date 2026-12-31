import { useState } from "react";

const CLUSTERS = [{id:0,name:"CLIENT & INTERFACE",x:44.0,y:133.0,w:196.0,h:268.0,accent:"#60a5fa"},{id:1,name:"CORE RUNTIME",x:328.0,y:217.0,w:310.9,h:100.0,accent:"#a78bfa"},{id:2,name:"DATA & OUTPUT",x:726.9,y:78.0,w:196.0,h:100.0,accent:"#34d399"},{id:3,name:"RUNTIME & CI",x:726.9,y:198.0,w:196.0,h:268.0,accent:"#60a5fa"}];
const NODES = [{id:0,name:"React UI",step:0,x:58.0,y:163.0,w:168.0,h:56.0,stripe:"#60a5fa",code:"RE",bg:"#06b6d4",fg:"#0f172a"},{id:1,name:"CLI",step:0,x:58.0,y:247.0,w:168.0,h:56.0,stripe:"#60a5fa",code:"RS",bg:"#ea580c",fg:"#ffffff"},{id:2,name:"SKILL.md",step:0,x:58.0,y:331.0,w:168.0,h:56.0,stripe:"#60a5fa",code:"CL",bg:"#d97706",fg:"#ffffff"},{id:3,name:"readme-visual-skill Core",step:1,x:342.0,y:247.0,w:282.9,h:56.0,stripe:"#a78bfa",code:"RS",bg:"#ea580c",fg:"#ffffff"},{id:4,name:"Gemini",step:2,x:740.9,y:108.0,w:168.0,h:56.0,stripe:"#34d399",code:"GM",bg:"#4285f4",fg:"#ffffff"},{id:5,name:"WASM",step:3,x:740.9,y:228.0,w:168.0,h:56.0,stripe:"#34d399",code:"WA",bg:"#7c3aed",fg:"#ffffff"},{id:6,name:"Docker",step:3,x:740.9,y:312.0,w:168.0,h:56.0,stripe:"#34d399",code:"DK",bg:"#0284c7",fg:"#ffffff"},{id:7,name:"GitHub CI",step:3,x:740.9,y:396.0,w:168.0,h:56.0,stripe:"#34d399",code:"GH",bg:"#334155",fg:"#ffffff"}];
const EDGES = [{id:0,from:0,to:3,d:"M 226.0 191.0 C 280.7 191.0, 285.3 275.0, 340.0 275.0",mx:283.0,my:233.0,label:"invoke"},{id:1,from:1,to:3,d:"M 226.0 275.0 C 280.7 275.0, 285.3 275.0, 340.0 275.0",mx:283.0,my:275.0,label:"invoke"},{id:2,from:2,to:3,d:"M 226.0 359.0 C 280.7 359.0, 285.3 275.0, 340.0 275.0",mx:283.0,my:317.0,label:"invoke"},{id:3,from:3,to:4,d:"M 624.9 275.0 C 679.6 275.0, 684.2 136.0, 738.9 136.0",mx:681.9,my:205.5,label:"data"},{id:4,from:3,to:5,d:"M 624.9 275.0 C 679.6 275.0, 684.2 256.0, 738.9 256.0",mx:681.9,my:265.5,label:"runtime"},{id:5,from:3,to:6,d:"M 624.9 275.0 C 679.6 275.0, 684.2 340.0, 738.9 340.0",mx:681.9,my:307.5,label:"runtime"},{id:6,from:3,to:7,d:"M 624.9 275.0 C 679.6 275.0, 684.2 424.0, 738.9 424.0",mx:681.9,my:349.5,label:"runtime"}];

export function ArchitectureFlow() {
  const [focus, setFocus] = useState<number | null>(null);
  const [step, setStep] = useState<number | null>(null);
  const active = (n: {id:number;step:number}) =>
    (focus === null && step === null) || focus === n.id || step === n.step ||
    (focus !== null && EDGES.some((e) => (e.from === focus && e.to === n.id) || (e.to === focus && e.from === n.id)));
  return (
    <div style={{background:"#090a10",color:"#eef2ff",border:"1px solid "+"#2f3756",borderRadius:12,padding:16,fontFamily:"ui-monospace,monospace"}}>
      <div style={{display:"flex",justifyContent:"space-between",alignItems:"center",marginBottom:10,gap:8,flexWrap:"wrap"}}>
        <strong>readme-visual-skill — Architecture</strong>
        <div style={{display:"flex",gap:6}}>
          <button type="button" onClick={() => {setFocus(null);setStep(null);}}>All</button>
          {CLUSTERS.map((c) => <button key={c.id} type="button" onClick={() => {setFocus(null);setStep(c.id);}}>{c.name}</button>)}
        </div>
      </div>
      <svg viewBox="0 0 967 506" style={{width:"100%",height:"auto",display:"block"}}>
        <defs><marker id="rv-arr" viewBox="0 0 10 10" refX="9" refY="5" markerWidth="7" markerHeight="7" orient="auto-start-reverse"><path d="M 0 1 L 10 5 L 0 9 z" fill="#a78bfa"/></marker></defs>
        {CLUSTERS.map((c) => <g key={c.id} opacity={step === null || step === c.id ? 1 : 0.25}><rect x={c.x} y={c.y} width={c.w} height={c.h} rx={12} fill="#1e243a" fillOpacity={0.35} stroke={c.accent} strokeDasharray="5 4"/><text x={c.x+14} y={c.y+4} fill={c.accent} fontSize={10} fontWeight={700}>{c.name}</text></g>)}
        {EDGES.map((e) => <g key={e.id} opacity={focus === null || e.from === focus || e.to === focus ? 1 : 0.2}><path d={e.d} fill="none" stroke="#a78bfa" strokeWidth={2} markerEnd="url(#rv-arr)"/>{e.label && <text x={e.mx} y={e.my-6} textAnchor="middle" fill="#dbeafe" fontSize={11}>{e.label}</text>}</g>)}
        {NODES.map((n) => <g key={n.id} onClick={() => setFocus(focus === n.id ? null : n.id)} style={{cursor:"pointer"}} opacity={active(n) ? 1 : 0.25}><rect x={n.x} y={n.y} width={n.w} height={n.h} rx={10} fill="#161a2b" stroke={focus === n.id ? n.stripe : "#2f3756"} strokeWidth={1.5}/><rect x={n.x} y={n.y} width={n.w} height={4} rx={2} fill={n.stripe}/>{n.code && <><rect x={n.x+12} y={n.y+18} width={32} height={22} rx={6} fill={n.bg}/><text x={n.x+28} y={n.y+33} textAnchor="middle" fill={n.fg} fontSize={10} fontWeight={700}>{n.code}</text></>}<text x={n.code ? n.x+54 : n.x+n.w/2} y={n.y+34} textAnchor={n.code ? "start" : "middle"} fill="#eef2ff" fontSize={13} fontWeight={600}>{n.name}</text></g>)}
      </svg>
    </div>
  );
}
