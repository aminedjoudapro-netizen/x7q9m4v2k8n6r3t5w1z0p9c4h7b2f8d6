// A small local WebGL2 atmosphere. It renders only while the dark UI is
// visible and motion is allowed; the existing CSS gradient is the fallback.
const vertexSource = `#version 300 es
in vec2 position;
out vec2 uv;
void main() { uv = position * .5 + .5; gl_Position = vec4(position, 0., 1.); }`;

const fragmentSource = `#version 300 es
precision mediump float;
in vec2 uv;
out vec4 color;
uniform float tick;
uniform vec2 pointer;
uniform vec2 ratio;
float field(vec2 p) {
  float v = 0.;
  v += sin(p.x * 8. + sin(p.y * 5. + tick * .16) * 1.8 + tick * .12) * .32;
  v += sin(p.y * 9. - p.x * 4. - tick * .13) * .18;
  v += sin((p.x + p.y) * 14. + tick * .08) * .08;
  return v;
}
void main() {
  vec2 p = (uv - .5) * vec2(ratio.x, 1.);
  vec2 m = (pointer - .5) * vec2(ratio.x, 1.);
  float veil = (1. - smoothstep(.05, .5, length(p - vec2(-.42, .19)))) * (.22 + field(p) * .16);
  float blue = (1. - smoothstep(.03, .6, length(p - vec2(.42, -.27)))) * (.16 + field(p + 3.1) * .13);
  float glow = (1. - smoothstep(.0, .24, length(p - m))) * .06;
  vec3 purple = vec3(.66, .12, .84);
  vec3 azure = vec3(.13, .43, .92);
  float alpha = clamp(veil + blue + glow, 0., .35);
  vec3 rgb = (purple * max(veil, 0.) + azure * max(blue, 0.) + vec3(.8, .55, 1.) * glow) / max(alpha, .001);
  color = vec4(rgb, alpha);
}`;

function shader(gl, kind, source) {
  const item = gl.createShader(kind);
  gl.shaderSource(item, source);
  gl.compileShader(item);
  if (!gl.getShaderParameter(item, gl.COMPILE_STATUS)) {
    gl.deleteShader(item);
    return null;
  }
  return item;
}

export function mountAmbient() {
  const canvas = document.createElement("canvas");
  canvas.className = "ambient-canvas";
  canvas.setAttribute("aria-hidden", "true");
  document.body.prepend(canvas);
  const gl = canvas.getContext("webgl2", { alpha: true, premultipliedAlpha: false,
    antialias: false, depth: false, stencil: false,
    powerPreference: "low-power", preserveDrawingBuffer: false });
  if (!gl) { canvas.remove(); return { destroy() {} }; }
  const v = shader(gl, gl.VERTEX_SHADER, vertexSource);
  const f = shader(gl, gl.FRAGMENT_SHADER, fragmentSource);
  if (!v || !f) { if (v) gl.deleteShader(v); if (f) gl.deleteShader(f); canvas.remove(); return { destroy() {} }; }
  const program = gl.createProgram();
  gl.attachShader(program, v);
  gl.attachShader(program, f);
  gl.linkProgram(program);
  gl.deleteShader(v);
  gl.deleteShader(f);
  if (!gl.getProgramParameter(program, gl.LINK_STATUS)) {
    gl.deleteProgram(program); canvas.remove(); return { destroy() {} };
  }
  const vertices = gl.createBuffer();
  gl.bindBuffer(gl.ARRAY_BUFFER, vertices);
  gl.bufferData(gl.ARRAY_BUFFER, new Float32Array([-1,-1, 1,-1, -1,1, 1,1]), gl.STATIC_DRAW);
  gl.useProgram(program);
  const position = gl.getAttribLocation(program, "position");
  gl.enableVertexAttribArray(position);
  gl.vertexAttribPointer(position, 2, gl.FLOAT, false, 0, 0);
  const timeUniform = gl.getUniformLocation(program, "tick");
  const pointerUniform = gl.getUniformLocation(program, "pointer");
  const ratioUniform = gl.getUniformLocation(program, "ratio");
  const reduced = matchMedia("(prefers-reduced-motion: reduce)");
  let frame = 0;
  let last = 0;
  let destroyed = false;
  let mouseX = .5;
  let mouseY = .5;

  function level() {
    if (document.hidden || reduced.matches || matchMedia("(forced-colors: active)").matches ||
        document.documentElement.dataset.reduceMotion === "true" ||
        document.documentElement.dataset.theme === "light") return "off";
    const q = document.documentElement.dataset.graphicsQuality || "auto";
    return q === "high" ? "high" : q === "low" || q === "off" ? "off" : "balanced";
  }
  function draw(now) {
    frame = 0;
    if (destroyed) return;
    const q = level();
    if (q === "off") { canvas.hidden = true; return; }
    canvas.hidden = false;
    // The ambient layer is decorative. Keep the default well below the
    // interactive frame rate so it leaves room for diagnostics and charts.
    const interval = q === "high" ? 33 : 125;
    if (now - last >= interval) {
      last = now;
      const scale = q === "high" ? .65 : .30;
      const width = Math.max(1, Math.round(innerWidth * scale));
      const height = Math.max(1, Math.round(innerHeight * scale));
      if (canvas.width !== width || canvas.height !== height) { canvas.width = width; canvas.height = height; }
      gl.viewport(0, 0, width, height);
      gl.uniform1f(timeUniform, now / 1000);
      gl.uniform2f(pointerUniform, mouseX, mouseY);
      gl.uniform2f(ratioUniform, width / height, 1);
      gl.drawArrays(gl.TRIANGLE_STRIP, 0, 4);
    }
    frame = requestAnimationFrame(draw);
  }
  function resume() { if (!frame && level() !== "off") frame = requestAnimationFrame(draw); else if (level() === "off") canvas.hidden = true; }
  function move(event) { mouseX = event.clientX / Math.max(1, innerWidth); mouseY = 1 - event.clientY / Math.max(1, innerHeight); }
  document.addEventListener("visibilitychange", resume);
  document.addEventListener("pointermove", move, { passive: true });
  reduced.addEventListener("change", resume);
  const observer = new MutationObserver(resume);
  observer.observe(document.documentElement, { attributes: true,
    attributeFilter: ["data-graphics-quality", "data-reduce-motion", "data-theme"] });
  resume();
  return { destroy() {
    destroyed = true;
    if (frame) cancelAnimationFrame(frame);
    document.removeEventListener("visibilitychange", resume);
    document.removeEventListener("pointermove", move);
    reduced.removeEventListener("change", resume);
    observer.disconnect();
    gl.deleteBuffer(vertices);
    gl.deleteProgram(program);
    canvas.remove();
  } };
}
