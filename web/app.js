import init, { WasmMolecule } from "./pkg/molecule_viewer.js";

const ATOM_VERTEX_SRC = `#version 300 es
layout (location = 0) in vec3 aPos;
layout (location = 1) in vec3 aNormal;
layout (location = 2) in vec3 iCenter;
layout (location = 3) in float iRadius;
layout (location = 4) in vec3 iColor;

uniform mat4 uView;
uniform mat4 uProj;

out vec3 vNormal;
out vec3 vWorldPos;
out vec3 vColor;

void main() {
    vec3 worldPos = iCenter + aPos * iRadius;
    gl_Position = uProj * uView * vec4(worldPos, 1.0);
    vNormal = aNormal;
    vWorldPos = worldPos;
    vColor = iColor;
}
`;

const BOND_VERTEX_SRC = `#version 300 es
layout (location = 0) in vec3 aPos;
layout (location = 1) in vec3 aNormal;
layout (location = 2) in vec3 iA;
layout (location = 3) in vec3 iB;
layout (location = 4) in float iRadius;

uniform mat4 uView;
uniform mat4 uProj;

out vec3 vNormal;
out vec3 vWorldPos;
out vec3 vColor;

void main() {
    vec3 axis = iB - iA;
    float len = length(axis);
    vec3 dir = len > 1e-5 ? axis / len : vec3(0.0, 1.0, 0.0);
    vec3 upRef = abs(dir.y) < 0.9 ? vec3(0.0, 1.0, 0.0) : vec3(1.0, 0.0, 0.0);
    vec3 right = normalize(cross(upRef, dir));
    vec3 fwd = cross(dir, right);

    vec3 worldPos = iA + (right * aPos.x + fwd * aPos.z) * iRadius + dir * (aPos.y * len);
    gl_Position = uProj * uView * vec4(worldPos, 1.0);
    vNormal = normalize(right * aNormal.x + fwd * aNormal.z);
    vWorldPos = worldPos;
    vColor = vec3(0.74, 0.78, 0.85);
}
`;

const FRAGMENT_SRC = `#version 300 es
precision highp float;

in vec3 vNormal;
in vec3 vWorldPos;
in vec3 vColor;

uniform vec3 uEyePos;

out vec4 FragColor;

void main() {
    vec3 n = normalize(vNormal);
    vec3 l = normalize(vec3(0.55, 0.80, 0.65));
    vec3 v = normalize(uEyePos - vWorldPos);
    vec3 h = normalize(l + v);

    float diff = max(dot(n, l), 0.0);
    float spec = pow(max(dot(n, h), 0.0), 42.0);
    float rim = pow(1.0 - max(dot(n, v), 0.0), 2.5);

    vec3 color = vColor * (0.28 + 0.72 * diff)
               + vec3(0.28) * spec
               + vColor * 0.14 * rim;
    FragColor = vec4(color, 1.0);
}
`;

function compileShader(gl, type, src) {
    const shader = gl.createShader(type);
    gl.shaderSource(shader, src);
    gl.compileShader(shader);
    if (!gl.getShaderParameter(shader, gl.COMPILE_STATUS)) {
        const log = gl.getShaderInfoLog(shader);
        gl.deleteShader(shader);
        throw new Error(`Shader error: ${log}`);
    }
    return shader;
}

function createProgram(gl, vertSrc, fragSrc) {
    const vert = compileShader(gl, gl.VERTEX_SHADER, vertSrc);
    const frag = compileShader(gl, gl.FRAGMENT_SHADER, fragSrc);
    const prog = gl.createProgram();
    gl.attachShader(prog, vert);
    gl.attachShader(prog, frag);
    gl.linkProgram(prog);
    gl.deleteShader(vert);
    gl.deleteShader(frag);
    if (!gl.getProgramParameter(prog, gl.LINK_STATUS)) {
        const log = gl.getProgramInfoLog(prog);
        gl.deleteProgram(prog);
        throw new Error(`Program link error: ${log}`);
    }
    return prog;
}

function buildSphereMesh(latBands = 18, lonBands = 28) {
    const verts = [];
    const indices = [];
    for (let lat = 0; lat <= latBands; lat++) {
        const theta = (lat * Math.PI) / latBands;
        const sinT = Math.sin(theta);
        const cosT = Math.cos(theta);
        for (let lon = 0; lon <= lonBands; lon++) {
            const phi = (lon * 2 * Math.PI) / lonBands;
            const x = Math.cos(phi) * sinT;
            const y = cosT;
            const z = Math.sin(phi) * sinT;
            verts.push(x, y, z, x, y, z);
        }
    }
    for (let lat = 0; lat < latBands; lat++) {
        for (let lon = 0; lon < lonBands; lon++) {
            const first = lat * (lonBands + 1) + lon;
            const second = first + lonBands + 1;
            indices.push(first, second, first + 1);
            indices.push(second, second + 1, first + 1);
        }
    }
    return {
        vertices: new Float32Array(verts),
        indices: new Uint16Array(indices),
    };
}

function buildCylinderMesh(segments = 16) {
    const verts = [];
    const indices = [];
    for (let i = 0; i <= segments; i++) {
        const angle = (i * 2 * Math.PI) / segments;
        const x = Math.cos(angle);
        const z = Math.sin(angle);
        verts.push(x, 0.0, z, x, 0.0, z);
        verts.push(x, 1.0, z, x, 0.0, z);
    }
    for (let i = 0; i < segments; i++) {
        const b0 = i * 2;
        const t0 = b0 + 1;
        const b1 = b0 + 2;
        const t1 = b0 + 3;
        indices.push(b0, t0, b1);
        indices.push(t0, t1, b1);
    }
    return {
        vertices: new Float32Array(verts),
        indices: new Uint16Array(indices),
    };
}

function mat4Perspective(fovRad, aspect, near, far) {
    const f = 1.0 / Math.tan(fovRad * 0.5);
    const nf = 1.0 / (near - far);
    return new Float32Array([
        f / aspect, 0, 0, 0,
        0, f, 0, 0,
        0, 0, (far + near) * nf, -1,
        0, 0, 2 * far * near * nf, 0,
    ]);
}

function mat4LookAt(eye, target, up) {
    let zx = eye[0] - target[0];
    let zy = eye[1] - target[1];
    let zz = eye[2] - target[2];
    const zLen = Math.hypot(zx, zy, zz) || 1;
    zx /= zLen; zy /= zLen; zz /= zLen;

    let xx = up[1] * zz - up[2] * zy;
    let xy = up[2] * zx - up[0] * zz;
    let xz = up[0] * zy - up[1] * zx;
    const xLen = Math.hypot(xx, xy, xz) || 1;
    xx /= xLen; xy /= xLen; xz /= xLen;

    const yx = zy * xz - zz * xy;
    const yy = zz * xx - zx * xz;
    const yz = zx * xy - zy * xx;

    return new Float32Array([
        xx, yx, zx, 0,
        xy, yy, zy, 0,
        xz, yz, zz, 0,
        -(xx * eye[0] + xy * eye[1] + xz * eye[2]),
        -(yx * eye[0] + yy * eye[1] + yz * eye[2]),
        -(zx * eye[0] + zy * eye[1] + zz * eye[2]),
        1,
    ]);
}

/** Fetches the samples list from manifest.json (generated by `make manifest`). */
async function fetchSampleList() {
    const res = await fetch("../samples/manifest.json");
    if (!res.ok) throw new Error("manifest.json not found — run `make manifest`");
    const names = await res.json();
    return names.map(name => ({
        name,
        download_url: `../samples/${name}`,
    }));
}

/** Populates the <select> and returns the download_url of the first entry. */
async function populateSampleSelect(select) {
    let samples;
    try {
        samples = await fetchSampleList();
    } catch (e) {
        select.innerHTML = `<option value="" disabled>${e.message}</option>`;
        return null;
    }
    select.innerHTML = "";
    for (const { name, download_url } of samples) {
        const opt = document.createElement("option");
        opt.value = download_url;
        opt.textContent = name
            .replace(/\.mol$/i, "")
            .replace(/_/g, " ");
        select.appendChild(opt);
    }
    return samples[0]?.download_url ?? null;
}
async function main() {
    const canvas = document.getElementById("gl-canvas");
    const gl = canvas.getContext("webgl2", { antialias: true });
    const metaEl = document.getElementById("meta");
    const errEl = document.getElementById("error");
    const sampleSelect = document.getElementById("sample-select");
    const fileInput = document.getElementById("file-input");
    const resetBtn = document.getElementById("reset-btn");

    if (!gl) {
        metaEl.textContent = "";
        errEl.textContent = "WebGL2 is not supported in this browser.";
        return;
    }

    const wasm = await init();

    const atomProg = createProgram(gl, ATOM_VERTEX_SRC, FRAGMENT_SRC);
    const bondProg = createProgram(gl, BOND_VERTEX_SRC, FRAGMENT_SRC);

    const sphere = buildSphereMesh();
    const cylinder = buildCylinderMesh();

    // Atom VAO + buffers
    const atomVao = gl.createVertexArray();
    const atomMeshVbo = gl.createBuffer();
    const atomMeshEbo = gl.createBuffer();
    const atomInstVbo = gl.createBuffer();

    gl.bindVertexArray(atomVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, atomMeshVbo);
    gl.bufferData(gl.ARRAY_BUFFER, sphere.vertices, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, 12);

    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, atomMeshEbo);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, sphere.indices, gl.STATIC_DRAW);

    gl.bindBuffer(gl.ARRAY_BUFFER, atomInstVbo);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 3, gl.FLOAT, false, 28, 0);
    gl.vertexAttribDivisor(2, 1);
    gl.enableVertexAttribArray(3);
    gl.vertexAttribPointer(3, 1, gl.FLOAT, false, 28, 12);
    gl.vertexAttribDivisor(3, 1);
    gl.enableVertexAttribArray(4);
    gl.vertexAttribPointer(4, 3, gl.FLOAT, false, 28, 16);
    gl.vertexAttribDivisor(4, 1);

    // Bond VAO + buffers
    const bondVao = gl.createVertexArray();
    const bondMeshVbo = gl.createBuffer();
    const bondMeshEbo = gl.createBuffer();
    const bondInstVbo = gl.createBuffer();

    gl.bindVertexArray(bondVao);
    gl.bindBuffer(gl.ARRAY_BUFFER, bondMeshVbo);
    gl.bufferData(gl.ARRAY_BUFFER, cylinder.vertices, gl.STATIC_DRAW);
    gl.enableVertexAttribArray(0);
    gl.vertexAttribPointer(0, 3, gl.FLOAT, false, 24, 0);
    gl.enableVertexAttribArray(1);
    gl.vertexAttribPointer(1, 3, gl.FLOAT, false, 24, 12);

    gl.bindBuffer(gl.ELEMENT_ARRAY_BUFFER, bondMeshEbo);
    gl.bufferData(gl.ELEMENT_ARRAY_BUFFER, cylinder.indices, gl.STATIC_DRAW);

    gl.bindBuffer(gl.ARRAY_BUFFER, bondInstVbo);
    gl.enableVertexAttribArray(2);
    gl.vertexAttribPointer(2, 3, gl.FLOAT, false, 28, 0);
    gl.vertexAttribDivisor(2, 1);
    gl.enableVertexAttribArray(3);
    gl.vertexAttribPointer(3, 3, gl.FLOAT, false, 28, 12);
    gl.vertexAttribDivisor(3, 1);
    gl.enableVertexAttribArray(4);
    gl.vertexAttribPointer(4, 1, gl.FLOAT, false, 28, 24);
    gl.vertexAttribDivisor(4, 1);

    gl.bindVertexArray(null);
    gl.enable(gl.DEPTH_TEST);

    let currentMol = null;
    let atomCount = 0;
    let bondInstanceCount = 0;
    let defaultDistance = 6.0;

    const camera = { yaw: 0.5, pitch: 0.35, distance: 6.0 };

    function resetCamera() {
        camera.yaw = 0.5;
        camera.pitch = 0.35;
        camera.distance = defaultDistance;
    }

    function loadMolText(text) {
        errEl.textContent = "";
        let nextMol;
        try {
            nextMol = new WasmMolecule(text);
        } catch (err) {
            errEl.textContent = String(err);
            return;
        }

        if (currentMol) {
            currentMol.free();
        }
        currentMol = nextMol;

        atomCount = currentMol.atom_count();
        bondInstanceCount = currentMol.bond_instance_count();
        defaultDistance = Math.max(2.5, currentMol.bounding_radius() * 2.8);
        resetCamera();

        // Zero-copy views straight into WASM linear memory
        const atomSlice = new Float32Array(
            wasm.memory.buffer,
            currentMol.atoms_ptr(),
            currentMol.atoms_len()
        );
        gl.bindBuffer(gl.ARRAY_BUFFER, atomInstVbo);
        gl.bufferData(gl.ARRAY_BUFFER, atomSlice, gl.STATIC_DRAW);

        const bondSlice = new Float32Array(
            wasm.memory.buffer,
            currentMol.bonds_ptr(),
            currentMol.bonds_len()
        );
        gl.bindBuffer(gl.ARRAY_BUFFER, bondInstVbo);
        gl.bufferData(gl.ARRAY_BUFFER, bondSlice, gl.STATIC_DRAW);

        metaEl.textContent = `${currentMol.name()} — ${atomCount} atoms, ${currentMol.bond_count()} bonds`;
    }

    async function loadSample(url) {
        const res = await fetch(url);
        if (!res.ok) {
            errEl.textContent = `Failed to load ${url}`;
            return;
        }
        loadMolText(await res.text());
    }

    // Orbit controls
    let dragging = false;
    let lastX = 0;
    let lastY = 0;

    canvas.addEventListener("pointerdown", (e) => {
        dragging = true;
        lastX = e.clientX;
        lastY = e.clientY;
        canvas.setPointerCapture(e.pointerId);
    });
    canvas.addEventListener("pointermove", (e) => {
        if (!dragging) return;
        const dx = e.clientX - lastX;
        const dy = e.clientY - lastY;
        lastX = e.clientX;
        lastY = e.clientY;
        camera.yaw -= dx * 0.008;
        camera.pitch = Math.max(-1.5, Math.min(1.5, camera.pitch + dy * 0.008));
    });
    canvas.addEventListener("pointerup", () => { dragging = false; });
    canvas.addEventListener("wheel", (e) => {
        e.preventDefault();
        camera.distance = Math.max(1.2, Math.min(80.0, camera.distance * (1 + e.deltaY * 0.001)));
    }, { passive: false });

    sampleSelect.addEventListener("change", () => loadSample(sampleSelect.value));
    resetBtn.addEventListener("click", resetCamera);
    fileInput.addEventListener("change", async () => {
        const file = fileInput.files?.[0];
        if (file) loadMolText(await file.text());
    });
    window.addEventListener("dragover", (e) => e.preventDefault());
    window.addEventListener("drop", async (e) => {
        e.preventDefault();
        const file = e.dataTransfer?.files?.[0];
        if (file) loadMolText(await file.text());
    });

    // Populate dropdown from GitHub API (or local fallback) then load first sample.
    const firstUrl = await populateSampleSelect(sampleSelect);

    const atomUniforms = {
        view: gl.getUniformLocation(atomProg, "uView"),
        proj: gl.getUniformLocation(atomProg, "uProj"),
        eye: gl.getUniformLocation(atomProg, "uEyePos"),
    };
    const bondUniforms = {
        view: gl.getUniformLocation(bondProg, "uView"),
        proj: gl.getUniformLocation(bondProg, "uProj"),
        eye: gl.getUniformLocation(bondProg, "uEyePos"),
    };

    function render() {
        const dpr = window.devicePixelRatio || 1;
        const w = Math.floor(canvas.clientWidth * dpr);
        const h = Math.floor(canvas.clientHeight * dpr);
        if (canvas.width !== w || canvas.height !== h) {
            canvas.width = w;
            canvas.height = h;
        }
        gl.viewport(0, 0, canvas.width, canvas.height);
        gl.clearColor(0.075, 0.086, 0.122, 1.0);
        gl.clear(gl.COLOR_BUFFER_BIT | gl.DEPTH_BUFFER_BIT);

        if (atomCount > 0) {
            const aspect = canvas.height > 0 ? canvas.width / canvas.height : 1;
            const eye = [
                camera.distance * Math.cos(camera.pitch) * Math.sin(camera.yaw),
                camera.distance * Math.sin(camera.pitch),
                camera.distance * Math.cos(camera.pitch) * Math.cos(camera.yaw),
            ];
            const view = mat4LookAt(eye, [0, 0, 0], [0, 1, 0]);
            const proj = mat4Perspective(Math.PI / 4, aspect, 0.05, 200.0);

            gl.useProgram(atomProg);
            gl.uniformMatrix4fv(atomUniforms.view, false, view);
            gl.uniformMatrix4fv(atomUniforms.proj, false, proj);
            gl.uniform3fv(atomUniforms.eye, eye);
            gl.bindVertexArray(atomVao);
            gl.drawElementsInstanced(gl.TRIANGLES, sphere.indices.length, gl.UNSIGNED_SHORT, 0, atomCount);

            if (bondInstanceCount > 0) {
                gl.useProgram(bondProg);
                gl.uniformMatrix4fv(bondUniforms.view, false, view);
                gl.uniformMatrix4fv(bondUniforms.proj, false, proj);
                gl.uniform3fv(bondUniforms.eye, eye);
                gl.bindVertexArray(bondVao);
                gl.drawElementsInstanced(gl.TRIANGLES, cylinder.indices.length, gl.UNSIGNED_SHORT, 0, bondInstanceCount);
            }
        }

        requestAnimationFrame(render);
    }

    if (firstUrl) await loadSample(firstUrl);
    requestAnimationFrame(render);
}

main();
