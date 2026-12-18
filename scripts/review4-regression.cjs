const fs=require('fs'),ts=require('typescript'),assert=require('assert/strict');
function load(file,deps={}){const exports={};new Function('exports','require','localStorage','window',ts.transpileModule(fs.readFileSync(file,'utf8'),{compilerOptions:{module:ts.ModuleKind.CommonJS,target:ts.ScriptTarget.ES2022,jsx:ts.JsxEmit.ReactJSX}}).outputText)(exports,n=>deps[n]||require(n),{getItem:()=> 'false',setItem:()=>{}},deps.window||{});return exports;}
const failures=[];function check(label,run){try{run();console.log('PASS',label)}catch(e){failures.push(label);console.log('FAIL',label,e.message)}}
check('width fit means 100%',()=>{const {getPdfLayout}=load('src/pdf/pdfViewport.ts');assert.equal(getPdfLayout(960,540,1200,700,'fit-width',1).zoom,1)});
check('initial document view fits the full page', () => {
  const { getPdfLayout, INITIAL_DOCUMENT_ZOOM_MODE, PAGE_PADDING, stepZoom } = load('src/pdf/pdfViewport.ts');
  const cases = [
    { page: [595, 842], viewport: [640, 835] },
    { page: [842, 595], viewport: [1200, 700] },
  ];
  for (const { page, viewport } of cases) {
    const layout = getPdfLayout(...page, ...viewport, INITIAL_DOCUMENT_ZOOM_MODE, 1);
    assert.ok(layout.width + PAGE_PADDING <= viewport[0]);
    assert.ok(layout.height + PAGE_PADDING <= viewport[1]);
    assert.ok(getPdfLayout(...page, ...viewport, 'fit-width', 1).height + PAGE_PADDING > viewport[1]);
  }
  assert.equal(stepZoom(1, -1), 0.95);
  assert.equal(stepZoom(0.95, -1), 0.9);
});
check('visible slide sound overrides stale legacy mute',()=>{let starts=0;const param={setValueAtTime:()=>{},exponentialRampToValueAtTime:()=>{}};class AudioContext{state='running';currentTime=1;destination={};createOscillator(){return {frequency:param,connect:()=>{},start:()=>starts++,stop:()=>{}}}createGain(){return {gain:param,connect:()=>{}}}}const {SoundEngine}=load('src/utils/soundEngine.ts',{window:{AudioContext}});new SoundEngine().playSlideSwitch('soft');assert.ok(starts>0,'selected soft sound was silently blocked')});
check('presentation popup is inside the presentation stacking layer',()=>{let stateIndex=0,states=[],portal;const react={useState:init=>{const i=stateIndex++;if(!(i in states))states[i]=init;return[states[i],v=>states[i]=typeof v==='function'?v(states[i]):v]},useRef:v=>({current:v}),useEffect:()=>{}};global.window={innerWidth:1440,innerHeight:900};const presentation={name:'presentation'},body={name:'body'};global.document={body,fullscreenElement:{name:'html'},querySelector:()=>presentation};const jsx={jsx:(type,props)=>({type,props}),jsxs:(type,props)=>({type,props})};const {ToolDock}=load('src/components/ToolDock.tsx',{'react':react,'react/jsx-runtime':jsx,'react-dom':{createPortal:(node,target)=>{portal={node,target};return portal}},'./NumericDial':{},'./WorkspaceIcons':load('src/components/WorkspaceIcons.tsx',{'react/jsx-runtime':jsx}),'window':global.window});const p={activeTool:'pen',penColor:'#000',penWidth:4,highlighterColor:'#ff0',highlighterWidth:20,laserColor:'#f00',shapeType:'rectangle',shapeFill:false,onSelectTool:()=>{}};let tree=ToolDock(p);tree.props.children.flat().find(x=>x?.props?.['aria-label']==='펜 (P)').props.onClick({currentTarget:{getBoundingClientRect:()=>({left:600,width:32,top:850})}});stateIndex=0;ToolDock(p);assert.equal(portal.target,presentation)});
if(failures.length)process.exitCode=1;
check('laser projection is a dot without a body',()=>{const {renderLaser}=load('src/annotations/laserRenderer.ts');let lines=0,arcs=0;const ctx=new Proxy({},{get:(_o,k)=>k==='lineTo'?()=>lines++:k==='arc'?()=>arcs++:()=>{},set:()=>true});renderLaser(ctx,{x:.5,y:.5,active:true,color:'#f00',size:4,trail:[]},800,600);assert.equal(lines,0);assert.equal(arcs,1)});
check('independent notebook roundtrip excludes the slideshow',()=>{const validation=load('src/utils/projectValidation.ts');const files=load('src/utils/notebookFile.ts',{'./projectValidation':validation});const book={id:'independent',title:'과학 수업',pages:[{id:'p',title:'1',paper:'blank',color:'#ffffff'}],annotations:{1:[{id:'ink',tool:'pen',color:'#000000',width:4,opacity:1,points:[{x:.2,y:.3}]}]},view:{spread:1,zoom:1,mode:'fit-width'}};const content=files.encodeNotebookFile(book);assert.deepEqual(files.decodeNotebookFile(content),book);assert.ok(!content.includes('pdfBase64'));assert.throws(()=>files.decodeNotebookFile('{"format":"crowshow-notebook","version":9}'));assert.throws(()=>files.decodeNotebookFile(files.encodeNotebookFile({...book,pages:[]})))});
if(failures.length)process.exitCode=1;
