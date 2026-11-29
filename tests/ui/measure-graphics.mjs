// Windows browser benchmark. Run with the locked tests/ui Playwright dependency and a local Edge binary.
import { chromium } from "@playwright/test";
import { availableParallelism } from "node:os";
import { execFileSync } from "node:child_process";
import { parseArgs } from "node:util";
import { performance } from "node:perf_hooks";
import { readFile, realpath } from "node:fs/promises";
import { resolve, relative, isAbsolute, extname } from "node:path";
import { fileURLToPath } from "node:url";
import { setTimeout as sleep } from "node:timers/promises";
import { installEditionFixture } from "../editions/fixture.mjs";

const { values } = parseArgs({options:{
  root:{type:"string",default:fileURLToPath(new URL("../../",import.meta.url))},
  width:{type:"string",default:"1440"}, seconds:{type:"string",default:"20"},
  tier:{type:"string",default:"auto"}, motion:{type:"string",default:"no-preference"}
}});
const width = Number(values.width), seconds = Number(values.seconds);
if (![800,1440].includes(width) || !Number.isInteger(seconds) || seconds<20 || seconds>120 ||
    !["auto","low","high","off"].includes(values.tier) || !["reduce","no-preference"].includes(values.motion)) {
  throw new Error("Expected width 800/1440, duration 20–120 s, a graphics tier and a valid motion preference.");
}
const root = await realpath(values.root), ui = await realpath(resolve(root,"ui"));
const config = JSON.parse(await readFile(resolve(root,"tauri.conf.json"),"utf8"));
const origin = "http://systemworks.test";
const types = {".js":"text/javascript",".css":"text/css",".html":"text/html",".svg":"image/svg+xml",".webp":"image/webp",".png":"image/png",".woff2":"font/woff2"};
const browser = await chromium.launch({executablePath:process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH});
const round = n=>Math.round(n*100)/100;

function windowsWorkingSet(ids) {
  if (process.platform!=="win32") return null;
  const pids=ids.map(Number);
  if (!pids.length || !pids.every(n=>Number.isSafeInteger(n)&&n>0)) throw new Error("Invalid browser process sample");
  const ps = `@(Get-Process -Id ${pids.join(",")} -ErrorAction SilentlyContinue) | Measure-Object WorkingSet64 -Sum | Select-Object Count,Sum | ConvertTo-Json -Compress`;
  const totals=JSON.parse(execFileSync("powershell.exe",["-NoProfile","-NonInteractive","-Command",ps],{encoding:"utf8",windowsHide:true,timeout:10000}));
  return totals.Count===pids.length ? round(totals.Sum/1048576) : null;
}

try {
  const context=await browser.newContext({viewport:{width,height:820},locale:"en-US", timezoneId:"UTC",serviceWorkers:"block",reducedMotion:values.motion});
  const page=await context.newPage(), errors=[];
  page.on("pageerror",err=>errors.push(String(err)));
  await page.route("**/*",async route=>{
    const url=new URL(route.request().url()), asset=url.pathname==="/"?"index.html":url.pathname.slice(1);
    const type=types[extname(asset)], file=await realpath(resolve(ui,asset)).catch(()=>null);
    const rel=file ? relative(ui,file) : "..";
    if(url.origin!==origin || !type || !rel || rel.startsWith("..") || isAbsolute(rel)) {
      errors.push("Unexpected asset "+url.pathname); return route.abort();
    }
    await route.fulfill({body:await readFile(file),contentType:type,headers:asset==="index.html"?{"Content-Security-Policy":config.app.security.csp}:{}});
  });
  const report={timestamp:"2025-01-01T12:00:00Z",hardware:{cpu_name:"Fixture CPU",gpu_name:"Fixture GPU",memory_total_bytes:16*2**30,memory_used_bytes:5*2**30,disk_total_bytes:100*2**30,disk_free_bytes:60*2**30},diagnostics:{findings:[],checks:[]}};
  await page.addInitScript(installEditionFixture,{language:"en",report});
  await page.goto(origin);
  // Set preferences in the same page before re-rendering via the controls. Fixture initialization re-seeds on reload.
  await page.getByRole("heading",{level:1}).first().waitFor();
  await page.locator("#sidebar").getByRole("button",{name:"Settings",exact:true}).click();
  const motion=page.locator("#preference-motion");
  await motion.setChecked(values.motion==="reduce");
  const quality=page.locator("#preference-graphicsQuality");
  if (await quality.count()) await quality.selectOption(values.tier);
  else if(values.tier!=="auto") throw new Error("This revision has no graphics tier selector");
  await page.locator("#sidebar").getByRole("button",{name:"Hardware",exact:true}).click();
  await page.getByRole("heading",{level:1}).first().waitFor();
  await sleep(1500);
  const inspector=await browser.newBrowserCDPSession();
  const renderer=await context.newCDPSession(page);
  await renderer.send("Performance.enable");
  const processSnapshot=async()=>new Map((await inspector.send("SystemInfo.getProcessInfo")).processInfo.map(p=>[p.id,p.cpuTime]));
  const begin=await processSnapshot(), start=performance.now();
  await sleep(seconds*1000);
  const finish=await processSnapshot(), elapsed=(performance.now()-start)/1000;
  const samePids=[...finish.keys()].filter(pid=>begin.has(pid));
  const cpuDelta=samePids.reduce((sum,pid)=>sum+Math.max(0,finish.get(pid)-begin.get(pid)),0);
  const rendererStats=(await renderer.send("Performance.getMetrics")).metrics;
  const heap=rendererStats.find(entry=>entry.name==="JSHeapUsedSize");
  const ws=windowsWorkingSet([...finish.keys()]);
  const interaction=await page.evaluate(async ()=>{
    const scene=document.querySelector(".swg-scene"), rect=scene?.getBoundingClientRect();
    const times=[], box=document.documentElement;
    const begin=performance.now();
    let previous;
    await new Promise(resolve=>{
      function next(now) {
        if(previous!==undefined)times.push(now-previous);
        previous=now;
        if(scene && rect) {
          const progression=(now-begin)/3000;
          scene.dispatchEvent(new PointerEvent("pointermove",{bubbles:true,clientX:rect.left+rect.width*(0.5+0.35*Math.sin(progression*6.28)),clientY:rect.top+rect.height/2}));
        }
        if(now-begin>=3000)resolve(); else requestAnimationFrame(next);
      }
      requestAnimationFrame(next);
    });
    times.sort((a,b)=>a-b);
    const quantile=p=>times[Math.max(0,Math.ceil(p*times.length)-1)];
    return {scene:!!scene,quality:scene?.dataset.quality??null,sceneNodes:scene?.querySelectorAll("*").length??0,
      pageNodes:document.getElementsByTagName("*").length, horizontalOverflow:box.scrollWidth>box.clientWidth,
      frameCount:times.length, frameMedianMs:quantile(0.5), frameP95Ms:quantile(0.95),
      over32ms:times.filter(t=>t>32).length, effects:window.editionTest.effects, violations:window.editionTest.cspViolations};
  });
  if(errors.length || interaction.violations.length || Object.values(interaction.effects).some(Boolean))throw new Error(JSON.stringify({errors,interaction}));
  delete interaction.effects; delete interaction.violations;
  console.log(JSON.stringify({revision:execFileSync("git",["-C",root,"rev-parse","--short","HEAD"],{encoding:"utf8"}).trim(),
    browser:browser.version(),width,motion:values.motion,requested:values.tier,idleS:round(elapsed),sharedProcessCount:samePids.length,
    processCountStart:begin.size,processCountEnd:finish.size,cpuMachinePct:round(cpuDelta*100/elapsed/availableParallelism()),
    cpuOneCorePct:round(cpuDelta*100/elapsed),workingSetMiB:ws,rendererUsedJsMiB:heap?round(heap.value/1048576):null,
    ...interaction,frameMedianMs:round(interaction.frameMedianMs),frameP95Ms:round(interaction.frameP95Ms)}));
} finally {await browser.close();}

