//! GLSL ES 3.00 sources as passed to the compiler by the desktop renderer.

pub const VERT_SHADER: &str = r#"#version 300 es
precision highp float;
const vec2 POS[3] = vec2[3](
    vec2(-1.0, -1.0),
    vec2( 3.0, -1.0),
    vec2(-1.0,  3.0)
);
out vec2 vUv;
void main() {
    gl_Position = vec4(POS[gl_VertexID], 0.0, 1.0);
    vUv = POS[gl_VertexID] * 0.5 + 0.5;
}
"#;

pub const FRAG_SHADER: &str = r#"#version 300 es
precision highp float;

in vec2 vUv;
out vec4 fragColor;

uniform vec2 uRes;
uniform float uScale;       // world framing scale (~1.0 standard)
uniform float uYaw;         // camera orbit angle around Y (cat heading)
uniform float uLit;         // 1.0 = studio Cycles-style lit, 0.0 = flat toon
uniform float uSticker;     // 1.0 = die-cut white sticker outline
uniform float uEarStyle;    // 0.0 = round (Snowmei), 1.0 = pointy, 2.0 = fold

// Coat colors
uniform vec3 uFurColor;
uniform vec3 uFurShade;
uniform vec3 uEarOuter;
uniform vec3 uEarInner;
uniform vec3 uMarkColor;
uniform vec3 uEyeOuter;
uniform vec3 uEyeInner;
uniform vec3 uNoseColor;
uniform vec3 uPadColor;
uniform vec3 uTailTip;
uniform vec3 uStickerCol;
uniform vec3 uTongueCol;
uniform float uHasSpeckles;
uniform float uHasRosettes;
uniform float uHasCheeks;
uniform float uHasTailRings;
uniform float uHasBridge;
uniform float uHasPupil;
uniform float uEyeScale;
uniform float uTailThick;

// Posed 3D skeleton (world units: ground y=0, cat height ~66)
uniform vec3 uPelvis;
uniform vec3 uChest;
uniform vec3 uHead;
uniform mat3 uHeadRot;      // transforms world-offset into head-local space
uniform vec3 uRootPos;      // root translation
uniform mat3 uRootRotInv;   // transforms world->root-local
uniform float uRootSquash;

uniform vec4 uLegFL;        // xyz = paw pos, w = showPad (0..1)
uniform vec4 uLegFR;
uniform vec4 uLegBL;
uniform vec4 uLegBR;
uniform vec3 uTail[6];      // 6 spline control points (base -> tip)

uniform float uEyeOpen;     // 0..1
uniform float uEyeHappy;    // 0..1
uniform float uEyeDizzy;    // 0..1
uniform vec2 uEyeLook;      // -1..1
uniform float uMouthOpen;   // 0..1
uniform float uTime;

// Material IDs
const float MAT_FUR    = 1.0;
const float MAT_EYE    = 2.0;
const float MAT_NOSE   = 3.0;
const float MAT_BEAN   = 4.0;
const float MAT_MOUTH  = 5.0;
const float MAT_EARIN  = 6.0;
const float MAT_TAIL   = 7.0;
const float MAT_TONGUE = 8.0;

// Smooth minimum (exact metaball blend!)
float smin(float a, float b, float k) {
    float h = max(k - abs(a - b), 0.0) / k;
    return min(a, b) - h * h * k * 0.25;
}

float smax(float a, float b, float k) {
    return -smin(-a, -b, k);
}

float sdSphere(vec3 p, float r) {
    return length(p) - r;
}

float sdEllipsoid(vec3 p, vec3 r) {
    float k0 = length(p / r);
    float k1 = length(p / (r * r));
    return k0 * (k0 - 1.0) / max(k1, 1e-4);
}

float sdRoundCone(vec3 p, vec3 a, vec3 b, float r1, float r2) {
    vec3 ba = b - a;
    float l2 = dot(ba, ba);
    if (l2 < 1e-5) return length(p - a) - max(r1, r2);
    float rr = r1 - r2;
    float a2 = l2 - rr * rr;
    float il2 = 1.0 / l2;
    vec3 pa = p - a;
    float y = dot(pa, ba);
    float z = y - l2;
    vec3 xv = pa * l2 - ba * y;
    float x2 = dot(xv, xv);
    float y2 = y * y * l2;
    float z2 = z * z * l2;
    float k = sign(rr) * rr * rr * x2;
    if (sign(z) * a2 * z2 > k) return sqrt(x2 + z2) * il2 - r2;
    if (sign(y) * a2 * y2 < k) return sqrt(x2 + y2) * il2 - r1;
    return (sqrt(max(x2 * a2 * il2, 0.0)) + y * rr) * il2 - r1;
}

float sdCapsule(vec3 p, vec3 a, vec3 b, float r) {
    vec3 pa = p - a, ba = b - a;
    float h = clamp(dot(pa, ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0);
    return length(pa - ba * h) - r;
}

// Keep grounded booties level and tip raised pads toward the viewer-facing side.
void pawBasis(vec3 paw, vec3 shoulder, float showPad, out vec3 fwd, out vec3 up, out vec3 right) {
    vec3 limbDir = normalize(paw - shoulder + vec3(0.0, 0.0, 0.001));
    fwd = normalize(vec3(0.0, 0.0, 1.0) + showPad * (vec3(0.0, 0.22, 0.0) + 0.14 * limbDir));
    right = normalize(cross(vec3(0.0, 1.0, 0.0), fwd));
    up = cross(fwd, right);
}

// Global scene SDF returning vec3(distance, materialId, tailParamS)
vec3 mapScene(vec3 wp, out vec3 outBodyLocal, out vec3 outHeadLocal, out float outCrease) {
    // Transform world point into root-local cat frame
    vec3 rp = wp - (uRootPos + vec3(0.0, 14.0, 0.0));
    rp = uRootRotInv * rp;
    rp.y /= max(uRootSquash, 0.45);
    vec3 p = rp + vec3(0.0, 14.0, 0.0);
    outBodyLocal = p;

    // 1. Low belly bridge with a full rump and a narrower chest.
    float dPel = sdEllipsoid(p - uPelvis, vec3(11.15, 10.05, 10.75));
    float dCh = sdEllipsoid(p - uChest, vec3(9.25, 9.55, 9.6));
    vec3 bellyDrop = vec3(0.0, 1.0, 0.0);
    float dTorso = sdRoundCone(p, uPelvis - bellyDrop, uChest - bellyDrop, 9.1, 8.35);
    dTorso = smin(dTorso, dPel, 3.8);
    dTorso = smin(dTorso, dCh, 3.6);
    float dNeck = sdRoundCone(p, uChest + vec3(0.0, 0.5, -0.2), uHead + vec3(0.0, -5.7, -0.7), 7.6, 6.8);
    dTorso = smin(dTorso, dNeck, 3.8);

    // 2. Cute cozy stylized feline head (clean smooth cheeks, gentle muzzle)
    vec3 hp = uHeadRot * (p - uHead);
    outHeadLocal = hp;
    float dCranium = sdEllipsoid(hp - vec3(0.0, 0.5, 0.0), vec3(13.5, 11.6, 12.2));
    vec3 hpm = vec3(abs(hp.x), hp.y, hp.z);
    float dCheek = sdEllipsoid(hpm - vec3(7.4, -2.55, 2.65), vec3(7.0, 5.7, 7.05));
    float dMuzzle = sdEllipsoid(hp - vec3(0.0, -4.35, 8.85), vec3(4.65, 3.35, 4.0));
    float dChin = sdEllipsoid(hp - vec3(0.0, -6.8, 7.55), vec3(3.4, 2.35, 3.35));
    float dHead = smin(dCranium, dCheek, 4.8);
    dHead = smin(dHead, dMuzzle, 3.1);
    dHead = smin(dHead, dChin, 2.8);

    // Fit the eye and its shallow recess in the same outward-canted frame.
    float dEyes = 1e5;
    if (uEyeOpen > 0.14 && uEyeHappy < 0.45) {
        vec3 q = hpm - vec3(5.75, 1.15, 10.0);
        const mat2 eyeTurn = mat2(0.96, 0.28, -0.28, 0.96);
        q.xz = eyeTurn * q.xz;
        float eyeR = 4.15 * uEyeScale;
        float eyeH = eyeR * 0.94 * clamp(uEyeOpen, 0.18, 1.0);
        float reveal = smoothstep(0.14, 0.60, uEyeOpen) * (1.0 - smoothstep(0.30, 0.45, uEyeHappy));
        float dSocket = sdEllipsoid(q - vec3(0.0, 0.0, 1.85), vec3(eyeR + 0.26, eyeH + 0.23, 1.2));
        dHead = mix(dHead, smax(dHead, -dSocket, 0.65), reveal);
        dEyes = sdEllipsoid(q - vec3(0.0, 0.0, -1.8 * (1.0 - reveal)), vec3(eyeR, eyeH, 1.78 * uEyeScale));
    }

    // 3. Cute sculpted ears (Snowmei round / pointy / Scottish fold)
    float dEar;
    float dEarCup;
    if (uEarStyle < 0.5) {
        dEar = sdEllipsoid(hpm - vec3(9.75, 12.05, -0.65), vec3(4.4, 4.1, 3.6));
        dEarCup = sdEllipsoid(hpm - vec3(9.55, 11.8, 2.75), vec3(2.7, 2.65, 1.55));
        dEar = smax(dEar, -dEarCup, 0.75);
    } else if (uEarStyle < 1.5) {
        dEar = sdRoundCone(hpm, vec3(7.6, 8.5, -0.8), vec3(10.8, 21.0, -0.4), 5.4, 1.35);
        dEarCup = sdRoundCone(hpm, vec3(8.4, 10.0, 2.0), vec3(10.5, 18.2, 1.0), 2.5, 0.65);
        dEar = smax(dEar, -dEarCup, 0.65);
    } else {
        dEar = sdEllipsoid(hpm - vec3(10.2, 9.0, 1.8), vec3(5.2, 3.5, 3.8));
        dEarCup = 99.0;
    }
    dHead = smin(dEar, dHead, uEarStyle < 0.5 ? 3.4 : 2.8);

    // Subtle graphic chin-to-chest separation curve (matches Cat Cursor clean minimalism!)
    float headCrease = (1.0 - smoothstep(0.08, 0.85, abs(dHead - dTorso))) *
                       smoothstep(-2.0, 5.5, hp.z) *
                       (1.0 - smoothstep(-6.5, 3.0, hp.y));
    float dBody = smin(dTorso, dHead, 4.1);

    // 4. Start each knee-free taper inside the torso. Shape the fore bootie
    // and its raised pads in one frame so the beans follow its curved face.
    float dFront = 1e5;
    float dBeans = 1e5;
    for (int i = 0; i < 2; i++) {
        vec4 paw = i == 0 ? uLegFL : uLegFR;
        vec3 shoulder = uChest + vec3(i == 0 ? -4.6 : 4.6, -3.5, 0.65);
        vec3 lp = p - paw.xyz;
        if (paw.w > 0.0) {
            vec3 fwd, up, right;
            pawBasis(paw.xyz, shoulder, paw.w, fwd, up, right);
            lp = vec3(dot(lp, right), dot(lp, up), dot(lp, fwd));
        }
        float raised = smoothstep(0.16, 0.85, paw.w);
        vec3 bootCenter = vec3(0.0, mix(-0.3, 0.0, raised), mix(1.2, 0.65, raised));
        vec3 bootR = mix(vec3(3.3, 2.55, 3.6), vec3(3.75, 3.55, 3.45), raised);
        float dLeg = sdRoundCone(p, shoulder, paw.xyz, 4.5, mix(3.05, 3.2, raised));
        dLeg = smin(dLeg, sdEllipsoid(lp - bootCenter, bootR), 1.55);
        dFront = min(dFront, dLeg);
        dBody = smin(dBody, dLeg, 3.55);

        if (raised > 0.0) {
            vec3 padP = lp - bootCenter;
            padP.x = abs(padP.x);
            // Project each pad center onto the front of the bootie before embossing it.
            const vec2 inner = vec2(0.23, 0.47);
            const vec2 outer = vec2(0.56, 0.24);
            vec2 mainXY = vec2(0.0, -1.05);
            float mainY = mainXY.y / bootR.y;
            vec3 padZ = bootR.z * sqrt(1.0 - vec3(mainY * mainY, dot(inner, inner), dot(outer, outer)))
                      - mix(1.0, 0.24, raised);
            float dMain = sdEllipsoid(padP - vec3(mainXY, padZ.x), vec3(2.0, 1.35, 0.77));
            float dInner = sdEllipsoid(padP - vec3(inner * bootR.xy, padZ.y), vec3(0.69, 0.93, 0.65));
            float dOuter = sdEllipsoid(padP - vec3(outer * bootR.xy, padZ.z), vec3(0.68, 0.82, 0.65));
            dBeans = min(dBeans, min(dMain, min(dInner, dOuter)));
        }
    }

    vec3 shBL = uPelvis + vec3(-5.0, -3.05, -0.4);
    vec3 shBR = uPelvis + vec3( 5.0, -3.05, -0.4);
    float dBL = sdRoundCone(p, shBL, uLegBL.xyz, 4.95, 3.4);
    float dBR = sdRoundCone(p, shBR, uLegBR.xyz, 4.95, 3.4);
    // Reverse the bootie toe offset and extend its length during a hind kick.
    float kickBL = 1.0 - smoothstep(uPelvis.z - 8.5, uPelvis.z - 1.5, uLegBL.z);
    float kickBR = 1.0 - smoothstep(uPelvis.z - 8.5, uPelvis.z - 1.5, uLegBR.z);
    dBL = smin(dBL, sdEllipsoid(p - (uLegBL.xyz + vec3(0.0, -0.30, mix(1.5, -1.8, kickBL))), vec3(3.2, 2.5, mix(3.4, 3.9, kickBL))), 1.9);
    dBR = smin(dBR, sdEllipsoid(p - (uLegBR.xyz + vec3(0.0, -0.30, mix(1.5, -1.8, kickBR))), vec3(3.2, 2.5, mix(3.4, 3.9, kickBR))), 1.9);

    float legCrease = (1.0 - smoothstep(0.08, 0.90, abs(dFront - dTorso))) *
                      (1.0 - smoothstep(6.0, 16.0, p.y)) *
                      smoothstep(-2.0, 6.0, p.z);
    outCrease = max(headCrease * 0.52, legCrease * 0.48);

    dBody = smin(dBody, dBL, mix(3.55, 1.9, kickBL));
    dBody = smin(dBody, dBR, mix(3.55, 1.9, kickBR));

    // 5. Sleek graceful upward-curving plush tail
    float dTail = 1e5;
    float tailS = 0.0;
    float bestTD = 1e5;
    const float tailR[6] = float[6](3.35, 3.15, 2.95, 2.80, 2.60, 2.35);
    float tailThick = min(uTailThick, 1.04);
    for (int i = 0; i < 5; i++) {
        float s0 = float(i) / 5.0;
        float s1 = float(i + 1) / 5.0;
        float r0 = tailR[i] * tailThick;
        float r1 = tailR[i + 1] * tailThick;
        vec3 ba = uTail[i + 1] - uTail[i];
        float h = clamp(dot(p - uTail[i], ba) / max(dot(ba, ba), 1e-5), 0.0, 1.0);
        float ds = sdRoundCone(p, uTail[i], uTail[i + 1], r0, r1);
        if (ds < bestTD) {
            bestTD = ds;
            tailS = mix(s0, s1, h);
        }
        dTail = smin(dTail, ds, 1.2);
    }

    float matId = MAT_FUR;
    float dMin = dBody;
    dMin = smin(dBody, dTail, 3.3);
    if (dTail < dBody) matId = MAT_TAIL;

    // 6. Flush glossy liquid-black Mei Mei eyes (curved cleanly into the skull)
    if (dEyes < dMin) {
        dMin = dEyes;
        matId = MAT_EYE;
    }

    // 7. Crisp petite feline nose tucked cleanly on muzzle
    float dNose = sdEllipsoid(hp - vec3(0.0, -3.65, 12.65), vec3(1.85, 1.12, 1.05));
    dNose = smin(dNose, sdSphere(hp - vec3(0.0, -4.22, 12.55), 0.82), 0.52);
    if (dNose < dMin) {
        dMin = dNose;
        matId = MAT_NOSE;
    }

    // 8. Open mouth tongue for meow / wake-up yawn
    if (uMouthOpen > 0.12) {
        float dCav = sdEllipsoid(hp - vec3(0.0, -5.9, 11.4), vec3(1.8, 1.0 + 1.8 * uMouthOpen, 1.1));
        if (dCav < dMin) {
            dMin = dCav;
            matId = MAT_MOUTH;
        }
        float dTng = sdEllipsoid(hp - vec3(0.0, -6.3 - 0.45 * uMouthOpen, 11.8), vec3(1.3, 0.7 + 0.75 * uMouthOpen, 0.85));
        if (dTng < dMin) {
            dMin = dTng;
            matId = MAT_TONGUE;
        }
    }

    if (dBeans < dMin) {
        dMin = dBeans;
        matId = MAT_BEAN;
    }

    return vec3(dMin, matId, tailS);
}

// Convenience wrapper for normals/AO
float mapDist(vec3 wp) {
    vec3 a, b;
    float c;
    return mapScene(wp, a, b, c).x;
}

vec3 calcNormal(vec3 wp) {
    const float e = 0.22;
    vec2 h = vec2(e, -e);
    return normalize(
        h.xyy * mapDist(wp + h.xyy) +
        h.yyx * mapDist(wp + h.yyx) +
        h.yxy * mapDist(wp + h.yxy) +
        h.xxx * mapDist(wp + h.xxx)
    );
}

// Real 5-tap SDF ambient occlusion for unmistakable depth in every crease!
float calcAO(vec3 wp, vec3 n) {
    float occ = 0.0;
    float sca = 1.0;
    for (int i = 1; i <= 5; i++) {
        float h = 1.6 * float(i);
        float d = mapDist(wp + h * n);
        occ += (h - d) * sca;
        sca *= 0.68;
    }
    return clamp(1.0 - 0.065 * occ, 0.36, 1.0);
}

// Clean angular-stamp snow-leopard look-dev (organic brow flecks, open broken-ring rosettes,
// diagonal dusty-pink ear bowls, off-axis tail spots, and split smile welded in bone-local 3D).
float lookDisk(vec2 q, vec2 radius, float feather) {
    return 1.0 - smoothstep(1.0 - feather, 1.0 + feather, length(q / radius));
}

vec3 roundEarCupLocal(vec3 hpm) {
    vec3 q = hpm - vec3(10.0, 12.05, 2.55);
    return vec3(0.88295 * q.x - 0.46947 * q.z,
                q.y,
                0.46947 * q.x + 0.88295 * q.z);
}

float roundEarOuter(vec3 hpm) {
    return sdEllipsoid(hpm - vec3(9.75, 12.05, -0.65), vec3(4.4, 4.1, 3.6));
}

float roundEarCup(vec3 hpm) {
    return sdEllipsoid(roundEarCupLocal(hpm), vec3(2.55, 2.50, 1.95));
}

float rosette3D(vec3 local, vec3 axes, vec3 axis, float radius, float turn) {
    vec3 q = local / axes;
    float reach = dot(q, q);
    if (reach < 0.47 || reach > 2.16) return 0.0;
    vec3 direction = q * inversesqrt(reach);
    vec3 outward = normalize(axis);
    if (dot(direction, outward) < 0.75) return 0.0;
    vec3 across = normalize(cross(vec3(0.0, 1.0, 0.0), outward));
    vec3 up = cross(outward, across);
    vec2 uv = vec2(dot(direction, across), dot(direction, up)) / radius;
    float c = cos(turn), s = sin(turn);
    uv = mat2(c, s, -s, c) * uv;
    float mask = lookDisk(uv - vec2(-0.51,  0.35), vec2(0.36, 0.28), 0.21);
    mask = max(mask, lookDisk(uv - vec2( 0.08,  0.60), vec2(0.31, 0.26), 0.23));
    mask = max(mask, lookDisk(uv - vec2( 0.60,  0.14), vec2(0.29, 0.33), 0.21));
    mask = max(mask, lookDisk(uv - vec2( 0.32, -0.50), vec2(0.34, 0.24), 0.25));
    mask = max(mask, lookDisk(uv - vec2(-0.40, -0.43), vec2(0.25, 0.27), 0.25));
    return mask;
}

float lookTailSpot(vec3 bp, float tailS, float at, int segment, vec3 facing) {
    float along = (tailS - at) / 0.041;
    if (abs(along) >= 1.25) return 0.0;
    vec3 start = uTail[segment];
    vec3 span = uTail[segment + 1] - start;
    vec3 tangent = span * inversesqrt(max(dot(span, span), 1e-5));
    vec3 radial = bp - start;
    radial -= tangent * dot(radial, tangent);
    vec3 side = facing - tangent * dot(facing, tangent);
    float around = dot(radial, side) * inversesqrt(max(dot(radial, radial) * dot(side, side), 1e-5));
    float spotDistance = sqrt(along * along + 6.8 * max(0.0, 1.0 - around));
    return 1.0 - smoothstep(0.77, 1.24, spotDistance);
}

vec3 getFurAlbedo(vec3 bp, vec3 hp, float matId, float tailS) {
    vec3 col = uFurColor;
    if (matId == MAT_TAIL) {
        if (uHasRosettes > 0.5) {
            float spots = lookTailSpot(bp, tailS, 0.26, 1, vec3(-0.85, 0.55, 0.10));
            spots = max(spots, lookTailSpot(bp, tailS, 0.35, 1, vec3(0.88, 0.46, 0.15)));
            spots = max(spots, lookTailSpot(bp, tailS, 0.45, 2, vec3(0.13, 0.80, 0.59)));
            col = mix(col, uMarkColor, 0.72 * spots);
        }
        if (uHasTailRings > 0.5) {
            float secondary = 1.0 - smoothstep(0.012, 0.045, abs(tailS - 0.565));
            float primary = 1.0 - smoothstep(0.026, 0.038, abs(tailS - 0.715));
            col = mix(col, uTailTip, max(0.32 * secondary, 0.88 * primary));
            return mix(col, uTailTip, smoothstep(0.815, 0.844, tailS));
        }
        return mix(col, uTailTip, smoothstep(0.79, 0.82, tailS));
    }

    vec3 hpm = vec3(abs(hp.x), hp.y, hp.z);
    if (uHasRosettes > 0.5) {
        vec3 pel = bp - uPelvis;
        vec3 chest = bp - uChest;
        vec3 pelAxes = vec3(11.3, 10.1, 11.4);
        vec3 chestAxes = vec3(10.3, 9.8, 10.1);
        vec3 headAxes = vec3(13.5, 11.6, 12.2);
        float r = rosette3D(pel, pelAxes, vec3(-1.0, 0.05, -0.27), 0.41, 0.24);
        r = max(r, rosette3D(pel, pelAxes, vec3(1.0, 0.10, -0.33), 0.42, -0.36));
        r = max(r, rosette3D(pel, pelAxes, vec3(0.15, 0.61, -1.0), 0.43, 0.48));
        r = max(r, rosette3D(chest, chestAxes, vec3(-1.0, 0.53, 0.19), 0.34, -0.51));
        r = max(r, rosette3D(chest, chestAxes, vec3(1.0, 0.47, 0.23), 0.35, 0.31));
        vec3 skull = hp - vec3(0.0, 0.5, 0.0);
        r = max(r, rosette3D(skull, headAxes, vec3(-0.78, -0.18, -1.0), 0.31, -0.31));
        r = max(r, rosette3D(skull, headAxes, vec3(0.58, -0.13, -1.0), 0.33, 0.43));
        col = mix(col, uMarkColor, 0.86 * r);
    }

    if (uEarStyle < 0.5 && hp.y > 7.8 && hpm.x > 5.0) {
        vec3 cup = roundEarCupLocal(hpm);
        float skull = sdEllipsoid(hp - vec3(0.0, 0.5, 0.0), vec3(13.5, 11.6, 12.2));
        float rim = smoothstep(0.0, 1.5, skull) * smoothstep(9.0, 12.0, hp.y) *
                    (1.0 - smoothstep(0.28, 1.35, roundEarOuter(hpm)));
        float bowl = lookDisk(cup.xy, vec2(2.55, 2.50), 0.22) *
                     smoothstep(-2.85, -1.75, cup.z) * smoothstep(-0.3, 0.6, skull) *
                     (1.0 - smoothstep(0.25, 0.85, abs(roundEarCup(hpm))));
        col = mix(col, uEarOuter, 0.88 * rim);
        vec3 pink = mix(uEarOuter, uEarInner, mix(0.82, 0.98, smoothstep(-2.1, -0.65, cup.z)));
        col = mix(col, pink, bowl);
    } else if (uEarStyle >= 0.5 && uEarStyle < 1.5) {
        float rim = smoothstep(9.5, 13.0, hp.y) * smoothstep(5.4, 10.5, hpm.x);
        float cup = (1.0 - smoothstep(2.2, 4.2, length(hpm - vec3(10.5, 14.2, 1.6)))) *
                    smoothstep(-0.5, 1.4, hp.z);
        col = mix(col, uEarOuter, 0.90 * rim);
        col = mix(col, uEarInner, 0.85 * cup);
    }

    if (uHasSpeckles > 0.5 && hp.z > 3.0 && hp.y > 3.5 && abs(hp.x) < 6.9) {
        const vec4 flecks[17] = vec4[17](
            vec4(-4.5, 9.45, 0.47, 0.57), vec4(-2.7, 10.25, 0.50, 0.59),
            vec4(-0.8, 10.73, 0.46, 0.53), vec4( 1.2, 10.40, 0.51, 0.56),
            vec4( 3.2, 10.05, 0.45, 0.62), vec4( 5.0,  9.15, 0.49, 0.56),
            vec4(-5.5, 7.93, 0.48, 0.66), vec4(-3.5,  8.25, 0.55, 0.72),
            vec4(-1.5, 8.73, 0.50, 0.60), vec4( 0.4,  8.60, 0.45, 0.73),
            vec4( 2.35, 8.90, 0.56, 0.66), vec4( 4.1,  7.64, 0.52, 0.71),
            vec4(-2.65, 6.55, 0.44, 0.69), vec4(-0.75, 6.82, 0.49, 0.70),
            vec4( 1.36, 6.75, 0.50, 0.64), vec4( 2.85,  6.79, 0.40, 0.55),
            vec4( 0.10, 5.03, 0.45, 0.67)
        );
        float brow = 0.0;
        for (int i = 0; i < 17; ++i) {
            vec2 spot = hp.xy - flecks[i].xy;
            spot.x += 0.14 * spot.y;
            brow = max(brow, lookDisk(spot, flecks[i].zw, 0.42));
        }
        col = mix(col, uMarkColor, 0.76 * brow);
    }

    if (uHasBridge > 0.5 && hp.z > 8.0) {
        float width = mix(1.7, 2.65, smoothstep(-2.8, 2.7, hp.y));
        float bridge = lookDisk(vec2(hp.x, hp.y + 0.38), vec2(width, 3.82), 0.72);
        col = mix(col, uMarkColor, 0.19 * bridge);
    }

    if (uHasCheeks > 0.5 && hpm.x > 7.2 && hp.z > 1.8) {
        float sweep = atan(hpm.x, hp.z) * 11.0;
        float stripes = 0.0;
        for (int i = 0; i < 3; ++i) {
            float row = float(i);
            float x = sweep - (11.28 + 0.23 * row);
            float y = hp.y - (0.10 - 2.16 * row) + 0.26 * x + 0.14 * x * x;
            stripes = max(stripes, lookDisk(vec2(x, y), vec2(1.94 - 0.20 * row, 0.61), 0.29));
        }
        col = mix(col, uMarkColor, 0.90 * stripes);
    }

    if (uMouthOpen <= 0.12 && hp.z > 9.7 && abs(hp.x) < 3.2 && hp.y < -4.1) {
        float stem = 1.0 - smoothstep(0.27, 0.54,
            sdCapsule(hp, vec3(0.0, -4.45, 12.35), vec3(0.0, -6.14, 12.02), 0.09));
        float x = hpm.x;
        float y = -6.13 - 0.55 * x + 0.24 * x * x;
        float z = 12.06 - 0.17 * x * x;
        float lipDepth = length(vec2(hp.y - y, 0.54 * (hp.z - z)));
        float lip = (1.0 - smoothstep(0.28, 0.59, lipDepth)) *
                    (1.0 - smoothstep(1.93, 2.34, x));
        col = mix(col, uNoseColor, 0.97 * max(stem, lip));
    }

    if (uEyeHappy > 0.45 || uEyeOpen <= 0.14 || uEyeDizzy > 0.25) {
        vec2 eq = vec2(hpm.x - 5.75, hp.y - 1.15);
        float r = length(eq);
        if (hp.z > 6.8 && r < 4.6) {
            float line;
            if (uEyeDizzy > 0.25) {
                float a = atan(eq.y, eq.x) + uTime * 7.0 * (hp.x < 0.0 ? -1.0 : 1.0);
                line = (1.0 - smoothstep(0.20, 0.55, abs(sin(r * 2.2 - a)))) *
                       (1.0 - smoothstep(3.0, 3.9, r));
            } else if (uEyeHappy > 0.45) {
                float arcY = 0.5 + 2.0 * cos(clamp(eq.x / 3.2, -1.0, 1.0) * 1.45);
                line = (1.0 - smoothstep(0.26, 0.62, abs(eq.y - arcY + 0.9))) *
                       (1.0 - smoothstep(2.6, 3.3, abs(eq.x)));
            } else {
                float arcY = -0.2 - 1.3 * cos(clamp(eq.x / 3.2, -1.0, 1.0) * 1.35);
                line = (1.0 - smoothstep(0.24, 0.58, abs(eq.y - arcY + 0.5))) *
                       (1.0 - smoothstep(2.5, 3.2, abs(eq.x)));
            }
            col = mix(col, vec3(0.065), line);
        }
    }
    return col;
}

vec3 lookEyeSurface(vec3 hp) {
    vec3 hpm = vec3(abs(hp.x), hp.y, hp.z);
    vec3 q = hpm - vec3(5.75, 1.15, 10.0);
    const mat2 eyeTurn = mat2(0.96, 0.28, -0.28, 0.96);
    q.xz = eyeTurn * q.xz;
    q.x *= (hp.x < 0.0 ? -1.0 : 1.0);
    float eyeR = 4.15 * uEyeScale;
    vec3 axes = vec3(eyeR, eyeR * 0.94 * clamp(uEyeOpen, 0.18, 1.0), 1.78 * uEyeScale);
    return q / axes;
}

vec3 lookEyeIris(vec3 surface) {
    vec2 p = surface.xy - clamp(uEyeLook, vec2(-1.0), vec2(1.0)) * 0.18;
    float r = length(p);
    if (uHasPupil < 0.5) {
        float halo = smoothstep(0.35, 0.79, r) * (1.0 - smoothstep(0.93, 1.13, r));
        return mix(uEyeOuter * 0.74, uEyeInner, 0.53 * halo);
    }
    float lowerIris = smoothstep(-0.20, 0.54, -p.y);
    float color = (1.0 - smoothstep(0.61, 1.01, r)) * mix(0.46, 0.88, lowerIris);
    vec3 iris = mix(uEyeOuter, uEyeInner, color);
    iris = mix(iris, uEyeOuter * 0.50, 0.72 * smoothstep(0.76, 1.03, r));
    float pupil = lookDisk(p, vec2(0.38, 0.49), 0.16);
    return mix(iris, vec3(0.026, 0.021, 0.019), pupil);
}

vec3 lookEyeGlint(vec3 col, vec3 surface) {
    float front = smoothstep(0.16, 0.48, surface.z);
    float key = lookDisk(surface.xy - vec2(-0.27, 0.34), vec2(0.215, 0.170), 0.26);
    float fill = lookDisk(surface.xy - vec2(0.36, -0.18), vec2(0.15, 0.20), 0.65);
    col = mix(col, vec3(0.83, 0.87, 0.94), 0.24 * fill * front);
    return mix(col, vec3(1.0, 0.985, 0.96), 0.97 * key * front);
}

void main() {
    // Frame compact Snowmei cleanly in elevated studio collectible view matching Cat Cursor
    vec2 p2 = (vUv * 2.0 - 1.0) * vec2(uRes.x / max(uRes.y, 1.0), 1.0);
    float elev = 0.30; // ~17° friendly low-elevated view showing cute stubby rounded paws!
    float ce = cos(elev), se = sin(elev);
    float cy = cos(uYaw), sy = sin(uYaw);

    vec3 target = vec3(0.0, 21.5, 0.0);
    float camDist = 172.0 / max(uScale, 0.3);
    vec3 ro = target + vec3(-sy * ce, se, cy * ce) * camDist;
    vec3 fwd = normalize(target - ro);
    vec3 right = normalize(cross(fwd, vec3(0.0, 1.0, 0.0)));
    vec3 up = normalize(cross(right, fwd));

    vec3 rd = normalize(fwd * 2.55 + right * p2.x + up * p2.y);

    // Raymarch against true 3D SDF
    float t = max(0.0, camDist - 110.0);
    float tMax = camDist + 105.0;
    float minD = 1e5;
    float hitT = -1.0;
    float hitMat = 0.0;
    float hitTailS = 0.0;
    float hitCrease = 0.0;
    vec3 hitBP = vec3(0.0), hitHP = vec3(0.0);

    for (int i = 0; i < 68; i++) {
        vec3 wp = ro + rd * t;
        vec3 bp, hp;
        float cr;
        vec3 res = mapScene(wp, bp, hp, cr);
        float d = res.x;
        if (d < minD) minD = d;
        if (d < 0.14) {
            hitT = t;
            hitMat = res.y;
            hitTailS = res.z;
            hitBP = bp;
            hitHP = hp;
            hitCrease = cr;
            break;
        }
        t += max(d * 0.88, 0.22);
        if (t > tMax) break;
    }

    // Soft studio ground contact shadow plane at y = 0
    float gAlpha = 0.0;
    if (rd.y < -0.01) {
        float tg = -ro.y / rd.y;
        if (tg > 0.0 && (hitT < 0.0 || tg < hitT)) {
            vec3 gp = ro + rd * tg;
            float sh = smoothstep(24.0, 5.0, length((gp.xz - uRootPos.xz) * vec2(1.0, 1.0)));
            gAlpha = sh * 0.22;
        }
    }

    if (hitT < 0.0) {
        // Pure crisp die-cut warm-white vinyl sticker outline from exact SDF distance!
        if (uSticker > 0.5 && minD < 3.6) {
            float edge = smoothstep(2.65, 1.95, minD);
            float halo = smoothstep(3.6, 2.35, minD) * 0.14;
            if (edge > 0.02) {
                fragColor = vec4(uStickerCol, max(edge, gAlpha));
            } else {
                fragColor = vec4(vec3(0.08, 0.09, 0.12), max(halo, gAlpha));
            }
            return;
        }
        fragColor = vec4(0.0, 0.0, 0.0, gAlpha);
        return;
    }

    vec3 albedo = uFurColor;
    vec3 eyeSurface = vec3(0.0);
    float gloss = 0.0;
    float glossPower = 32.0;

    if (hitMat == MAT_EYE) {
        eyeSurface = lookEyeSurface(hitHP);
        albedo = lookEyeIris(eyeSurface);
    } else if (hitMat == MAT_NOSE) {
        albedo = uNoseColor;
        gloss = 0.18;
        glossPower = 35.0;
    } else if (hitMat == MAT_BEAN) {
        albedo = uPadColor;
        gloss = 0.43;
        glossPower = 54.0;
    } else if (hitMat == MAT_MOUTH) {
        albedo = vec3(0.14, 0.06, 0.07);
    } else if (hitMat == MAT_TONGUE) {
        albedo = uTongueCol;
        gloss = 0.09;
    } else {
        albedo = getFurAlbedo(hitBP, hitHP, hitMat, hitTailS);
    }

    vec3 col = albedo;
    if (uLit >= 0.5) {
        vec3 n = calcNormal(ro + rd * hitT);
        vec3 viewDir = -rd;
        vec3 keyDir = normalize(vec3(-0.38, 0.80, 0.48));
        vec3 fillDir = normalize(vec3(0.67, 0.31, 0.57));
        vec3 rimDir = normalize(vec3(0.18, 0.54, -0.82));
        float key = 0.5 + 0.5 * dot(n, keyDir);
        float fill = 0.5 + 0.5 * dot(n, fillDir);
        float graze = pow(1.0 - clamp(dot(n, viewDir), 0.0, 1.0), 2.25);
        float rim = graze * smoothstep(-0.50, 0.70, dot(n, rimDir));
        bool velvet = hitMat == MAT_FUR || hitMat == MAT_TAIL;

        if (velvet) {
            float light = clamp(0.77 + 0.20 * key + 0.07 * fill, 0.0, 1.02);
            float baseLuma = dot(uFurColor, vec3(0.2126, 0.7152, 0.0722));
            float pale = smoothstep(0.23, 0.74, baseLuma);
            float pigment = dot(albedo, vec3(0.2126, 0.7152, 0.0722));
            float pigmentLift = mix(1.0, mix(0.35, 1.0, smoothstep(0.18, 0.75, pigment)), pale);
            col = albedo * light;
            col += vec3(0.84, 0.90, 1.0) * pigmentLift *
                   (mix(0.092, 0.038, pale) * rim + mix(0.032, 0.013, pale) * key * key);
        } else if (hitMat != MAT_EYE) {
            float spec = pow(max(dot(n, normalize(keyDir + viewDir)), 0.0), glossPower) * gloss;
            col = albedo * (0.79 + 0.16 * key + 0.09 * fill);
            col += vec3(1.0, 0.96, 0.91) * spec + vec3(0.86, 0.91, 1.0) * (0.034 * rim);
        }
    }

    if (hitMat == MAT_FUR) {
        float pale = smoothstep(0.23, 0.74, dot(uFurColor, vec3(0.2126, 0.7152, 0.0722)));
        vec3 crease = mix(col + vec3(0.085, 0.090, 0.105), col * vec3(0.70, 0.73, 0.77), pale);
        col = mix(col, crease, hitCrease * (uLit >= 0.5 ? 0.62 : 0.44));
    } else if (hitMat == MAT_EYE) {
        col = lookEyeGlint(col, eyeSurface);
    }

    fragColor = vec4(clamp(col, 0.0, 1.0), 1.0);
}
"#;
