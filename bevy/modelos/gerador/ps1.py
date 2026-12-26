# O Leo no estilo PS1: malha de poucos polígonos com uma textura de 256 px pintada aqui, e os movimentos de
# agachar feitos por cinemática inversa, com o pé preso no chão.
#   blender -b --factory-startup --python-exit-code 1 -P ps1.py -- entrada.glb saida.glb
# Da entrada só são usados o esqueleto e os clips parado, andando e correndo; serve a própria saída.
import math
import sys

import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V

source, target = sys.argv[sys.argv.index('--') + 1:]
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=source)
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
for o in list(bpy.data.objects):
    if o is not arm:
        bpy.data.objects.remove(o)
for data in (bpy.data.meshes, bpy.data.materials, bpy.data.images):
    for item in list(data):
        data.remove(item)

# O personagem olha para +Y; os ossos `_l` ficam em -X.
REST = {b.name: b.head_local.copy() for b in arm.data.bones}

# ---------------------------------------------------------------- atlas

SIZE = 256
# região: (x, y, largura, altura) em pixels, a partir do canto de cima; e o que ela cobre, em metros ou 0..1.
REGIONS = {
    'face': ((0, 0, 96, 112), (-.14, .14), (1.91, 1.58)),
    'side': ((96, 0, 80, 112), (-.14, .17), (1.91, 1.58)),
    'back': ((176, 0, 80, 112), (-.14, .14), (1.91, 1.58)),
    'front': ((0, 112, 72, 88), (-.27, .27), (1.66, .96)),
    'rear': ((72, 112, 72, 88), (-.27, .27), (1.66, .96)),
    'arm': ((144, 112, 48, 144), (0, 1), (0, 1)),
    'leg': ((192, 112, 64, 144), (0, 1), (1.08, .06)),
    'shoe': ((0, 200, 72, 40), (-.10, .24), (.16, 0)),
}


def uv(region, a, b):
    (x, y, w, h), (a0, a1), (b0, b1) = REGIONS[region]
    u = min(max((a - a0) / (a1 - a0), 0), 1)
    v = min(max((b - b0) / (b1 - b0), 0), 1)
    return ((x + .5 + u * (w - 1)) / SIZE, 1 - (y + .5 + v * (h - 1)) / SIZE)


rng = np.random.default_rng(7)
atlas = np.zeros((SIZE, SIZE, 3))

SKIN, HAIR, BEARD = (202, 146, 112), (52, 36, 28), (62, 43, 33)
# Roupa em tom médio, para não virar silhueta preta no escuro.
HOOD, JEANS, SHOE, SOLE = (112, 114, 130), (78, 110, 154), (128, 126, 124), (214, 208, 196)


def paint(region, f):
    (x, y, w, h), (a0, a1), (b0, b1) = REGIONS[region]
    a = a0 + (a1 - a0) * (np.arange(w) / (w - 1))
    b = b0 + (b1 - b0) * (np.arange(h) / (h - 1))
    A, B = np.meshgrid(a, b)
    img = np.zeros((h, w, 3))
    f(img, A, B)
    atlas[y:y + h, x:x + w] = img


def fill(img, mask, color, k=1.0):
    img[mask] = np.clip(np.array(color) * k, 0, 255)


def shade(img, amount):
    img *= amount[..., None]


def oval(A, B, ca, cb, ra, rb):
    return ((A - ca) / ra) ** 2 + ((B - cb) / rb) ** 2 < 1


def hair_grain(img, mask, A, B):
    streak = (np.sin(A * 520 + np.sin(B * 90) * 2) > .45) & mask
    img[streak] *= 1.45


def face(img, X, Z):
    ax = np.abs(X)
    fill(img, X == X, SKIN)
    shade(img, 1 - .30 * np.clip((ax - .05) / .06, 0, 1))
    fill(img, oval(ax, Z, .045, 1.715, .03, .012), SKIN, 1.08)
    # órbitas, sobrancelhas, olhos
    fill(img, oval(ax, Z, .036, 1.748, .028, .017), SKIN, .74)
    fill(img, oval(ax, Z, .037, 1.772, .028, .0065), HAIR, .85)
    fill(img, oval(ax, Z, .036, 1.747, .016, .007), (226, 218, 206))
    fill(img, oval(ax, Z, .034, 1.747, .0065, .0075), (48, 30, 22))
    # óculos de armação escura
    ring = oval(ax, Z, .039, 1.747, .033, .024) & ~oval(ax, Z, .039, 1.747, .026, .0175)
    fill(img, ring, (26, 24, 28))
    fill(img, (ax < .012) & (np.abs(Z - 1.754) < .0035), (26, 24, 28))
    fill(img, (ax > .068) & (np.abs(Z - 1.753) < .004), (26, 24, 28))
    # nariz
    fill(img, (ax < .009) & (Z < 1.745) & (Z > 1.705), SKIN, 1.14)
    fill(img, (ax > .008) & (ax < .018) & (Z < 1.735) & (Z > 1.700), SKIN, .76)
    fill(img, oval(ax, Z, 0, 1.699, .022, .006), SKIN, .62)
    # barba moderada: costeletas, maxilar, queixo e bigode
    jaw = 1.692 + np.clip(ax - .025, 0, 1) * .55
    beard = (Z < jaw) | ((ax > .083) & (Z < 1.755))
    fill(img, beard, BEARD)
    img[beard & (rng.random(X.shape) < .22)] *= 1.35
    stubble = (~beard) & (Z < jaw + .012)
    img[stubble] *= .78
    fill(img, oval(X, Z, 0, 1.686, .036, .0085), BEARD, .8)
    fill(img, oval(X, Z, 0, 1.672, .022, .005), (150, 86, 76))
    # cabelo com a linha da testa
    hair = (Z > 1.815 - .012 * np.cos(X * 40) + np.clip(ax - .06, 0, 1) * -.6) | ((ax > .098) & (Z > 1.73))
    fill(img, hair, HAIR)
    hair_grain(img, hair, X, Z)
    fill(img, (~hair) & (Z > 1.800), SKIN, .82)
    # sombra do queixo
    shade(img, 1 - .35 * np.clip((1.64 - Z) / .05, 0, 1))


def side(img, Y, Z):
    fill(img, Y == Y, SKIN, .92)
    jaw = (Z < 1.690 + np.clip(.06 - Y, 0, 1) * .45) & (Y > .02)
    fill(img, jaw, BEARD)
    fill(img, (np.abs(Y - .045) < .016) & (Z < 1.76) & (Z > 1.66), BEARD)
    fill(img, (Z > 1.795) | ((Y < .0) & (Z > 1.68)) | ((Y < .045) & (Z > 1.775)), HAIR)
    hair_grain(img, (Z > 1.79) | (Y < -.01), Y, Z)
    # máquina rente dos lados, haste dos óculos e orelha
    fill(img, (Y < .03) & (Z < 1.79) & (Z > 1.68) & (rng.random(Y.shape) < .35), SKIN, .55)
    fill(img, (Y > .03) & (np.abs(Z - 1.752) < .004), (26, 24, 28))
    fill(img, oval(Y, Z, .018, 1.732, .022, .034), SKIN, .98)
    fill(img, oval(Y, Z, .018, 1.732, .010, .018), SKIN, .66)
    shade(img, 1 - .3 * np.clip((1.65 - Z) / .06, 0, 1))


def back(img, X, Z):
    fill(img, X == X, HAIR)
    hair_grain(img, X == X, X, Z)
    nape = Z < 1.695 + .02 * np.abs(X) / .1
    fill(img, nape, SKIN, .8)
    fill(img, nape & (np.abs(X) < .045) & (Z > 1.665), HAIR, 1.25)
    shade(img, 1 - .25 * np.clip(np.abs(X) / .12, 0, 1))


def folds(img, A, B, lines):
    """Vincos pintados: um traço escuro com um claro logo abaixo."""
    for a, b, long, slope in lines:
        along = np.abs(A - a) < long
        d = B - (b + (A - a) * slope)
        img[along & (np.abs(d) < .007)] *= .74
        img[along & (np.abs(d + .014) < .007)] *= 1.15


def torso_base(img, X, Z):
    fill(img, X == X, HOOD)
    shade(img, .80 + .30 * np.clip((Z - 1.0) / .55, 0, 1))
    shade(img, 1 - .28 * np.clip((np.abs(X) - .10) / .10, 0, 1))
    fill(img, Z < 1.055, HOOD, .66)
    img[(Z < 1.055) & (np.sin(X * 300) > .5)] *= 1.18
    fill(img, Z < .968, HOOD, .5)


def front(img, X, Z):
    torso_base(img, X, Z)
    # bolso canguru
    pocket = (Z > 1.08) & (Z < 1.23) & (np.abs(X) < .15 - np.clip(Z - 1.15, 0, 1) * .6)
    img[pocket] *= .86
    edge = pocket & ((Z > 1.215) | (np.abs(X) > .137 - np.clip(Z - 1.15, 0, 1) * .6))
    img[edge] *= .68
    folds(img, X, Z, [(-.09, 1.30, .07, .35), (.10, 1.34, .06, -.3), (0, 1.07, .12, 0)])
    # gola, cordões e crachá no cordão azul
    fill(img, oval(X, Z, 0, 1.585, .085, .055), HOOD, .55)
    fill(img, oval(X, Z, 0, 1.605, .055, .040), SKIN, .66)
    for s in (-1, 1):
        fill(img, (np.abs(X - s * .030) < .007) & (Z > 1.38) & (Z < 1.55), (204, 204, 200))
        lanyard = np.abs(X - s * np.clip((Z - 1.34) * .36, 0, 1)) < .009
        fill(img, lanyard & (Z > 1.34) & (Z < 1.57), (40, 92, 190))
    fill(img, (np.abs(X) < .042) & (Z > 1.24) & (Z < 1.345), (232, 228, 216))
    fill(img, (np.abs(X) < .042) & (Z > 1.318) & (Z < 1.345), (40, 92, 190))
    fill(img, (np.abs(X + .016) < .015) & (Z > 1.262) & (Z < 1.308), SKIN)


def rear(img, X, Z):
    torso_base(img, X, Z)
    # capuz caído: contorno claro e sombra embaixo
    d = np.abs(X) * 1.15 + (1.56 - Z) * .9
    img[(d < .19) & (Z < 1.62)] *= 1.16
    img[(d >= .19) & (d < .215)] *= .62
    fill(img, (np.abs(X) < .008) & (Z > 1.40) & (Z < 1.55), HOOD, .7)
    folds(img, X, Z, [(-.08, 1.22, .08, -.2), (.09, 1.17, .07, .25), (0, 1.29, .05, 0)])
    img[np.abs(X) < .006] *= .86


def arm_paint(img, U, T):
    hand = T > .80
    fill(img, ~hand, HOOD)
    shade(img, 1.08 - .22 * T)
    folds(img, U, T, [(.5, .40, .5, .03), (.3, .46, .3, -.05), (.6, .12, .3, .08), (.5, .70, .5, 0)])
    fill(img, (T > .735) & ~hand, HOOD, .62)
    fill(img, hand, SKIN, .95)
    img[hand & (T > .92) & (np.sin(U * 50) > .7)] *= .7
    # a volta começa na frente: o meio é a parte de trás
    shade(img, 1 - .16 * np.clip(1 - np.abs(U - .25) * 5, 0, 1))


def leg_paint(img, U, Z):
    fill(img, U == U, JEANS)
    shade(img, .86 + .2 * np.clip((Z - .1) / .9, 0, 1))
    front_, back_ = np.minimum(U, 1 - U), np.abs(U - .5)
    img[(front_ < .07) & (Z > .3)] *= 1.2
    for seam in (.25, .75):
        img[np.abs(U - seam) < .016] *= .72
    folds(img, U, Z, [(.5, .53, .16, 0), (.5, .49, .1, .1), (0, .56, .14, -.1), (1, .56, .14, .1),
                      (.2, .17, .16, .15), (.8, .19, .16, -.15)])
    # bolsos de trás e cós
    pocket = (back_ < .17) & (back_ > .03) & (Z < .95) & (Z > .87)
    img[pocket] *= .84
    img[pocket & ((Z > .935) | (Z < .885))] *= .8


def shoe(img, Y, Z):
    fill(img, Y == Y, SHOE)
    fill(img, Z < .035, SOLE)
    fill(img, (Z >= .035) & (Z < .048), SHOE, .55)
    fill(img, (Y > .03) & (Y < .13) & (Z > .075) & (np.sin(Y * 260) > .2), SOLE, .95)
    fill(img, (Y < -.01) & (Z > .06), SHOE, .75)


for name, f in (('face', face), ('side', side), ('back', back), ('front', front), ('rear', rear),
                ('arm', arm_paint), ('leg', leg_paint), ('shoe', shoe)):
    paint(name, f)
# Grão leve e 5 bits por cor, como no PS1.
atlas *= 1 + (rng.random((SIZE, SIZE, 1)) - .5) * .12
atlas = np.round(np.clip(atlas, 0, 255) / 8) * 8 / 255

image = bpy.data.images.new('leo', SIZE, SIZE, alpha=True)
image.pixels = np.dstack([atlas[::-1], np.ones((SIZE, SIZE, 1))]).astype(np.float32).ravel()
image.pack()

# ---------------------------------------------------------------- malha

points, weights, faces, coords = [], [], [], []


def point(p, w):
    points.append(V(p))
    weights.append(w)
    return len(points) - 1


def face_(ids, uvs, inside):
    """Um polígono virado para fora de `inside`."""
    p = [points[i] for i in ids]
    middle = sum(p, V()) / len(p)
    normal = V()
    for i in range(len(p)):
        normal += (p[i] - middle).cross(p[(i + 1) % len(p)] - middle)
    if normal.dot(middle - inside) < 0:
        ids, uvs = ids[::-1], uvs[::-1]
    faces.append(ids)
    coords.append(uvs)


def loft(rings, sides, mapping, caps=(True, True)):
    """`rings`: (centro, raio de lado, raio de frente, pesos, eixo). O ângulo 0 é a frente (+Y)."""
    built = []
    for centre, rx, ry, w, axis in rings:
        axis = V(axis).normalized()
        front_ = V((0, 0, 1)) if abs(axis.y) > .9 else V((0, 1, 0))
        ahead = (front_ - axis * front_.dot(axis)).normalized()
        across = ahead.cross(axis).normalized()
        if across.x < 0:
            across = -across
        ids = []
        for i in range(sides):
            a = math.tau * i / sides
            ids.append(point(V(centre) + across * (rx * math.sin(a)) + ahead * (ry * math.cos(a)), w))
        built.append((V(centre), ids))
    for r in range(len(built) - 1):
        (c0, a), (c1, b) = built[r], built[r + 1]
        for i in range(sides):
            j = (i + 1) % sides
            quad = [a[i], a[j], b[j], b[i]]
            ring = [r, r, r + 1, r + 1]
            turn = [i / sides, (i + 1) / sides, (i + 1) / sides, i / sides]
            face_(quad, mapping(quad, ring, turn), (c0 + c1) / 2)
    for end, wanted, other in ((0, caps[0], 1), (-1, caps[1], -2)):
        if wanted:
            c, ids = built[end]
            r = end % len(built)
            turn = [i / sides for i in range(sides)]
            face_(list(ids), mapping(ids, [r] * sides, turn), built[other][0])


def head_map(quad, ring, turn):
    middle = sum((points[i] for i in quad), V()) / len(quad)
    a = math.degrees(math.atan2(middle.x, middle.y - .035))
    if abs(a) < 62 and middle.z < 1.85:
        return [uv('face', points[i].x, points[i].z) for i in quad]
    if abs(a) > 125:
        return [uv('back', points[i].x, points[i].z) for i in quad]
    return [uv('side', points[i].y, points[i].z) for i in quad]


def torso_map(quad, ring, turn):
    middle = sum((points[i] for i in quad), V()) / len(quad)
    region = 'front' if middle.y > -.005 else 'rear'
    return [uv(region, points[i].x, points[i].z) for i in quad]


up = (0, 0, 1)
# tronco, do quadril aos ombros
loft([((0, .000, .950), .204, .122, {'pelvis': 1}, up),
      ((0, .000, 1.060), .190, .122, {'pelvis': .6, 'spine_01': .4}, up),
      ((0, -.005, 1.150), .150, .100, {'spine_01': .5, 'spine_02': .5}, up),
      ((0, -.008, 1.260), .170, .112, {'spine_02': .4, 'spine_03': .6}, up),
      ((0, -.008, 1.390), .205, .128, {'spine_03': 1}, up),
      ((0, -.005, 1.500), .222, .115, {'spine_03': 1}, up),
      ((0, .000, 1.565), .170, .092, {'spine_03': 1}, up),
      ((0, .012, 1.615), .078, .072, {'spine_03': .7, 'neck_01': .3}, up)], 10, torso_map)

# capuz caído nas costas
hood = [point(p, {'spine_03': 1}) for p in
        ((-.12, -.075, 1.605), (.12, -.075, 1.605), (.085, -.175, 1.53), (-.085, -.175, 1.53),
         (0, -.150, 1.42), (-.10, -.09, 1.50), (.10, -.09, 1.50))]
for ids in ((0, 1, 2, 3), (3, 2, 4), (0, 3, 5), (1, 6, 2), (3, 4, 5), (2, 6, 4)):
    q = [hood[i] for i in ids]
    face_(q, [uv('rear', points[i].x, points[i].z + .02) for i in q], V((0, -.08, 1.52)))

# pescoço
loft([((0, .012, 1.585), .070, .068, {'spine_03': .5, 'neck_01': .5}, up),
      ((0, .022, 1.650), .062, .064, {'neck_01': 1}, up),
      ((0, .034, 1.700), .060, .062, {'neck_01': .4, 'head': .6}, up)], 8,
     lambda q, r, t: [uv('side', points[i].y, points[i].z) for i in q], (False, False))

# cabeça, com o volume do cabelo nos anéis de cima
h = {'head': 1}
first_head = len(points)
loft([((0, .075, 1.640), .042, .044, h, up),
      ((0, .060, 1.665), .077, .080, h, up),
      ((0, .048, 1.705), .092, .096, h, up),
      ((0, .040, 1.750), .100, .104, h, up),
      ((0, .036, 1.800), .104, .110, h, up),
      ((0, .030, 1.845), .098, .103, h, up),
      ((0, .025, 1.875), .060, .068, h, up)], 12, head_map)


def wedge(corners, w, mapping, sides):
    ids = [point(p, w) for p in corners]
    inside = sum((points[i] for i in ids), V()) / len(ids)
    for face_ids in sides:
        q = [ids[i] for i in face_ids]
        face_(q, [mapping(points[i]) for i in q], inside)


# topete: sobe na frente e cai para trás
wedge([(-.075, .128, 1.832), (.080, .128, 1.832), (.062, .150, 1.882), (-.050, .148, 1.892),
       (-.060, .020, 1.868), (.065, .020, 1.868)], h, lambda p: uv('back', .11 + p.x * .2, p.z - .05),
      ((0, 1, 2, 3), (3, 2, 5, 4), (0, 3, 4), (1, 5, 2), (0, 4, 5, 1)))
# nariz e orelhas
wedge([(-.020, .136, 1.705), (.020, .136, 1.705), (0, .168, 1.708), (0, .138, 1.750)], h,
      lambda p: uv('face', p.x * .7, p.z), ((0, 2, 3), (1, 3, 2), (0, 1, 2)))
for s in (-1, 1):
    wedge([(s * .098, .030, 1.708), (s * .098, .062, 1.735), (s * .100, .042, 1.768),
           (s * .122, .022, 1.748)], h, lambda p: uv('side', p.y - .02, p.z), ((0, 1, 3), (1, 2, 3), (2, 0, 3)))


# Cabeça um pouco maior que o natural, como nos modelos da época; a textura já foi presa aos pontos.
for i in range(first_head, len(points)):
    points[i] = V((0, .035, 1.66)) + (points[i] - V((0, .035, 1.66))) * 1.08


def lerp(a, b, t):
    return a.lerp(b, t)


for s, side_name in ((-1, 'l'), (1, 'r')):
    shoulder, elbow, wrist = (REST[f'{n}_{side_name}'] for n in ('upperarm', 'lowerarm', 'hand'))
    up_, fore = elbow - shoulder, wrist - elbow
    U, L, H = f'upperarm_{side_name}', f'lowerarm_{side_name}', f'hand_{side_name}'
    tip = wrist + fore.normalized() * .17
    spots = [  # (ponto, raio lado, raio frente, pesos, eixo, posição na textura)
        (lerp(shoulder, elbow, -.02) + V((-s * .045, 0, -.030)), .040, .050, {f'clavicle_{side_name}': .8, U: .2}, up_, .00),
        (lerp(shoulder, elbow, .22), .062, .066, {U: 1}, up_, .14),
        (lerp(shoulder, elbow, .82), .050, .052, {U: .8, L: .2}, up_, .34),
        (elbow, .050, .052, {U: .5, L: .5}, up_ + fore, .41),
        (lerp(elbow, wrist, .18), .048, .050, {U: .2, L: .8}, fore, .47),
        (lerp(elbow, wrist, .90), .042, .044, {L: 1}, fore, .76),
        (lerp(elbow, wrist, .97), .027, .027, {L: .5, H: .5}, fore, .81),
        (lerp(wrist, tip, .35), .024, .048, {H: 1}, fore, .87),
        (lerp(wrist, tip, .70), .020, .044, {H: 1}, fore, .93),
        (tip, .012, .025, {H: 1}, fore, 1.0),
    ]
    loft([(p[0], p[1] * 1.12, p[2] * 1.12) + p[3:5] for p in spots], 7, lambda q, r, t, spots=spots:
         [uv('arm', turn, spots[ring][5]) for ring, turn in zip(r, t)])
    thumb = wrist + fore.normalized() * .05 + V((0, .042, 0))
    wedge([thumb + V((-.012, 0, 0)), thumb + V((.012, 0, 0)), thumb + V((0, -.012, .030)),
           thumb + fore.normalized() * .055 + V((0, .026, 0))], {H: 1}, lambda p: uv('arm', .3, .86),
          ((0, 1, 3), (1, 2, 3), (2, 0, 3), (0, 2, 1)))

    hip, knee, ankle = (REST[f'{n}_{side_name}'] for n in ('thigh', 'calf', 'foot'))
    T, C, F, B = (f'{n}_{side_name}' for n in ('thigh', 'calf', 'foot', 'ball'))
    thigh, shin = knee - hip, ankle - knee
    loft([(c, rx * 1.12, ry * 1.1, w, a) for c, rx, ry, w, a in [(hip + V((-s * .024, -.004, .030)), .070, .090, {'pelvis': .7, T: .3}, up),
          (hip + V((-s * .010, 0, -.050)), .078, .096, {'pelvis': .25, T: .75}, thigh),
          (lerp(hip, knee, .45), .078, .086, {T: 1}, thigh),
          (lerp(hip, knee, .86), .061, .066, {T: .8, C: .2}, thigh),
          (knee, .062, .068, {T: .5, C: .5}, thigh + shin),
          (lerp(knee, ankle, .14), .060, .066, {T: .2, C: .8}, shin),
          (lerp(knee, ankle, .45), .058, .064, {C: 1}, shin),
          (lerp(knee, ankle, .93), .056, .060, {C: .85, F: .15}, shin)]], 8,
         lambda q, r, t: [uv('leg', turn, points[i].z) for i, turn in zip(q, t)], (False, True))

    ahead = (0, 1, 0)
    loft([((ankle.x, -.070, .058), .046, .052, {F: 1}, ahead),
          ((ankle.x, -.030, .070), .060, .068, {F: 1}, ahead),
          ((ankle.x, .045, .068), .060, .064, {F: 1}, ahead),
          ((ankle.x, .130, .048), .064, .046, {F: .5, B: .5}, ahead),
          ((ankle.x, .215, .036), .050, .034, {B: 1}, ahead)], 8,
         lambda q, r, t: [uv('shoe', points[i].y, points[i].z) for i in q])

# A sola é achatada no chão.
for i, p in enumerate(points):
    if p.z < .03:
        points[i] = V((p.x, p.y, .002))

mesh = bpy.data.meshes.new('corpo')
mesh.from_pydata(points, [], faces)
layer = mesh.uv_layers.new(name='UVMap')
for polygon, uvs in zip(mesh.polygons, coords):
    polygon.use_smooth = False
    for loop, at in zip(polygon.loop_indices, uvs):
        layer.data[loop].uv = at
body = bpy.data.objects.new('corpo', mesh)
scene.collection.objects.link(body)
for bone in arm.data.bones:
    body.vertex_groups.new(name=bone.name)
for i, w in enumerate(weights):
    for bone, amount in w.items():
        body.vertex_groups[bone].add([i], amount, 'REPLACE')
body.parent = arm
body.modifiers.new('a', 'ARMATURE').object = arm

material = bpy.data.materials.new('leo')
material.use_nodes = True
nodes = material.node_tree.nodes
bsdf = nodes.get('Principled BSDF')
picture = nodes.new('ShaderNodeTexImage')
picture.image, picture.interpolation = image, 'Closest'
material.node_tree.links.new(picture.outputs['Color'], bsdf.inputs['Base Color'])
# Um mínimo de luz própria: de costas, no escuro, ele continua legível.
material.node_tree.links.new(picture.outputs['Color'], bsdf.inputs['Emission Color'])
bsdf.inputs['Emission Strength'].default_value = .035
bsdf.inputs['Roughness'].default_value = 1.0
bsdf.inputs['Metallic'].default_value = 0.0
bsdf.inputs['IOR'].default_value = 1.05
mesh.materials.append(material)
mesh.calc_loop_triangles()
print('TRIANGULOS', len(mesh.loop_triangles))

# ---------------------------------------------------------------- movimentos

order = []


def descend(bone):
    order.append(bone.name)
    for child in bone.children:
        descend(child)


for bone in arm.data.bones:
    if not bone.parent:
        descend(bone)

SIDES = ('l', 'r')
animation = arm.animation_data
for track in list(animation.nla_tracks):
    track.mute = True
    if track.name.startswith('agacha'):
        animation.nla_tracks.remove(track)
for action in list(bpy.data.actions):
    if action.name.startswith('agacha'):
        bpy.data.actions.remove(action)


def use(action):
    animation.action = action
    if action and action.slots:
        animation.action_slot = action.slots[0]


def sample(name, frame):
    """A pose de um clip: giro de cada osso a partir do repouso e posição das juntas."""
    use(bpy.data.actions[name])
    scene.frame_set(frame)
    turns = {k: (arm.pose.bones[k].matrix.to_quaternion()
                 @ arm.data.bones[k].matrix_local.to_quaternion().inverted()) for k in order}
    return turns, {k: arm.pose.bones[k].head.copy() for k in order}


standing, standing_at = sample('parado', 1)

# Em que ponto da volta de `andando` o pé esquerdo está mais à frente.
s0, e0 = bpy.data.actions['andando'].frame_range
use(bpy.data.actions['andando'])
lead = []
for i in range(40):
    f = s0 + (e0 - s0) * i / 40
    scene.frame_set(int(f), subframe=f % 1)
    lead.append(arm.pose.bones['foot_l'].head.y - arm.pose.bones['foot_r'].head.y)
LEAD = lead.index(max(lead)) / 40


def pitch(deg):
    """Positivo inclina para a frente (o que está em cima vai para +Y)."""
    return Quaternion((1, 0, 0), math.radians(-deg))


def yaw(deg):
    return Quaternion((0, 0, 1), math.radians(deg))


def roll(deg):
    return Quaternion((0, 1, 0), math.radians(deg))


def frame_of(direction, pole):
    d = direction.normalized()
    p = (pole - d * pole.dot(d)).normalized()
    return Matrix((d, p, d.cross(p))).transposed()


def aimed(bone, child, direction, pole, rest_pole=V((0, 1, 0))):
    """O giro que leva o osso do repouso para `direction`, com o joelho ou cotovelo virado para `pole`."""
    rest = REST[child] - REST[bone]
    return (frame_of(direction, pole) @ frame_of(rest, rest_pole).transposed()).to_quaternion()


def leg(hip, ankle, side_name, out):
    a = (REST[f'calf_{side_name}'] - REST[f'thigh_{side_name}']).length
    b = (REST[f'foot_{side_name}'] - REST[f'calf_{side_name}']).length
    reach = ankle - hip
    d = min(reach.length, (a + b) * .999)
    along = reach.normalized()
    pole = V((out, 1, 0))
    pole = (pole - along * pole.dot(along)).normalized()
    x = (a * a - b * b + d * d) / (2 * d)
    knee = hip + along * x + pole * math.sqrt(max(a * a - x * x, 0))
    return (aimed(f'thigh_{side_name}', f'calf_{side_name}', knee - hip, pole),
            aimed(f'calf_{side_name}', f'foot_{side_name}', ankle - knee, pole))


FOOT_REST = {s: REST[f'foot_{s}'] for s in SIDES}
BALL_FROM_ANKLE = {s: REST[f'ball_{s}'] - REST[f'foot_{s}'] for s in SIDES}
ANKLE_HEIGHT = FOOT_REST['l'].z


def planted(x, y, heel, side_name, lift=0.0):
    """Pé com a planta em `y` (posição do tornozelo com o pé chato) e o calcanhar levantado `heel` graus,
    girando na ponta: a ponta não sai do lugar."""
    turn = pitch(heel)
    ball = V((x, y + BALL_FROM_ANKLE[side_name].y, ANKLE_HEIGHT + BALL_FROM_ANKLE[side_name].z + lift))
    return ball - turn @ BALL_FROM_ANKLE[side_name], turn


def body_pose(pelvis, lean, twist, sway, look, arms):
    """Tronco inclinado `lean` graus, com o pescoço e a cabeça desfazendo quase tudo para olhar à frente."""
    turns = {}
    base = yaw(twist) @ roll(sway)
    turns['pelvis'] = base @ pitch(lean * .40)
    turns['spine_01'] = base @ pitch(lean * .62)
    turns['spine_02'] = yaw(-twist * .3) @ pitch(lean * .84)
    turns['spine_03'] = yaw(-twist) @ pitch(lean)
    turns['neck_01'] = pitch(lean * .55 + look * .5)
    turns['head'] = pitch(lean * .12 + look)
    for s, sign in (('l', -1), ('r', 1)):
        upper, fore = arms[s]
        turns[f'clavicle_{s}'] = turns['spine_03']
        u = aimed(f'upperarm_{s}', f'lowerarm_{s}', V((sign * upper[0], upper[1], upper[2])), V((0, 1, .3)))
        f = aimed(f'lowerarm_{s}', f'hand_{s}', V((sign * fore[0], fore[1], fore[2])), V((0, .3, 1)))
        turns[f'upperarm_{s}'], turns[f'lowerarm_{s}'], turns[f'hand_{s}'] = u, f, f
    return pelvis, turns


def with_legs(pose, feet, out=.22):
    pelvis, turns = pose
    for s, sign in (('l', -1), ('r', 1)):
        hip = pelvis + turns['pelvis'] @ (REST[f'thigh_{s}'] - REST['pelvis'])
        ankle, foot = feet[s]
        turns[f'thigh_{s}'], turns[f'calf_{s}'] = leg(hip, ankle, s, sign * out)
        turns[f'foot_{s}'] = foot
        # A ponta do pé continua no chão quando o calcanhar sobe.
        turns[f'ball_{s}'] = Quaternion() if ankle.z > ANKLE_HEIGHT and ankle.z - ANKLE_HEIGHT < .2 else foot
    return pelvis, turns


def crouched(phase):
    """Parado, agachado: pé esquerdo chato à frente, direito atrás na ponta. `phase` é a respiração."""
    breath = math.sin(math.tau * phase)
    arms = {'l': ((.22, .42, -1), (-.02, 1, -.25)), 'r': ((.26, .10, -1), (.02, .85, -.55))}
    pose = body_pose(V((0, -.09, .655 + .008 * breath)), 30 + 1.2 * breath, 4, 0, -4, arms)
    feet = {'l': planted(-.17, .17, 0, 'l'), 'r': planted(.19, -.27, 38, 'r')}
    return with_legs(pose, feet)


# Metros por volta: a planta recua a velocidade constante, e o jogo anda a volta pelo chão percorrido.
METRES, STANCE, FRAMES = 1.30, .62, 36


def sneaking(phase):
    """Andando agachado. O pé esquerdo está à frente quando `andando` também está."""
    travel = METRES * STANCE
    feet, forward = {}, {}
    for s, sign, offset in (('l', -1, 0), ('r', 1, .5)):
        p = (phase - LEAD + offset) % 1
        x = sign * .15
        if p < STANCE:
            t = p / STANCE
            y = travel * (.5 - t)
            heel = 38 * max(0, (t - .6) / .4) ** 2
            feet[s] = planted(x, y - .02, heel, s)
        else:
            t = (p - STANCE) / (1 - STANCE)
            # Sai e chega com a velocidade do apoio, para não dar tranco.
            v = -METRES * (1 - STANCE)
            y0, y1 = -travel / 2, travel / 2
            y = ((2 * t ** 3 - 3 * t ** 2 + 1) * y0 + (t ** 3 - 2 * t ** 2 + t) * v
                 + (-2 * t ** 3 + 3 * t ** 2) * y1 + (t ** 3 - t ** 2) * v)
            ease = t * t * (3 - 2 * t)
            feet[s] = planted(x, y - .02, 38 * (1 - ease), s, lift=.11 * math.sin(math.pi * t) ** 2)
        forward[s] = feet[s][0].y
    swing = (forward['l'] - forward['r']) / travel
    arms = {'l': ((.22, .18 - .30 * swing, -1), (-.02, 1, -.45 - .15 * swing)),
            'r': ((.22, .18 + .30 * swing, -1), (-.02, 1, -.45 + .15 * swing))}
    cycle = math.tau * (phase - LEAD)
    bob = -.022 * math.cos(2 * cycle - math.tau * STANCE)
    stance_side = -math.sin(cycle + math.tau * (.25 - STANCE / 2))
    pose = body_pose(V((-.030 * stance_side, -.06, .690 + bob)), 34 + 1.5 * math.cos(2 * cycle), 7 * swing,
                     2.0 * stance_side, -3, arms)
    return with_legs(pose, feet)


def smooth(t):
    return t * t * (3 - 2 * t)


def from_standing():
    pelvis = standing_at['pelvis'].copy()
    turns = dict(standing)
    feet = {s: (standing_at[f'foot_{s}'].copy(), standing[f'foot_{s}']) for s in SIDES}
    return pelvis, turns, feet


def lowering(k):
    """De pé (0, igual ao primeiro quadro de `parado`) até agachado (1). O pé esquerdo não sai do lugar até
    o fim do caminho que ele faz no ar; o direito dá um passo atrás."""
    start, turns0, feet0 = from_standing()
    low, turns1 = crouched(0)
    s = smooth(k)
    pelvis = start.lerp(low, s)
    turns = {n: turns0[n].slerp(turns1[n], s) for n in turns1}
    feet, moves = {}, {}
    for side_name, begin, end in (('l', .0, .55), ('r', .25, 1.0)):
        t = smooth(min(max((k - begin) / (end - begin), 0), 1))
        goal = planted(-.17, .17, 0, 'l') if side_name == 'l' else planted(.19, -.27, 38, 'r')
        ankle = feet0[side_name][0].lerp(goal[0], t)
        step = (goal[0] - feet0[side_name][0]).to_2d().length
        ankle.z += min(.07, step * .6) * math.sin(math.pi * t)
        feet[side_name] = (ankle, feet0[side_name][1].slerp(goal[1], t))
    _, solved = with_legs((pelvis, dict(turns)), feet, .22 * s)
    # A cinemática inversa não sabe a torção das pernas de `parado`: a diferença some aos poucos.
    _, first = with_legs((start, dict(turns0)), feet0, 0)
    for n in [f'{b}_{x}' for b in ('thigh', 'calf') for x in SIDES]:
        off = turns0[n] @ first[n].inverted()
        turns[n] = off.slerp(Quaternion(), s) @ solved[n]
    for n in [f'{b}_{x}' for b in ('foot', 'ball') for x in SIDES]:
        turns[n] = turns0[n].slerp(solved[n], smooth(min(k * 2, 1)))
    return pelvis, turns


def key(pose, frame, previous):
    pelvis, turns = pose
    world = {}
    for k in order:
        b, pb = arm.data.bones[k], arm.pose.bones[k]
        rest = b.matrix_local.to_quaternion()
        base = world[b.parent.name] @ b.parent.matrix_local.to_quaternion().inverted() @ rest if b.parent else rest
        world[k] = turns[k] @ rest if k in turns else base
        q = base.inverted() @ world[k]
        if k in previous and previous[k].dot(q) < 0:
            q.negate()
        previous[k] = q
        pb.rotation_mode = 'QUATERNION'
        pb.rotation_quaternion = q
        pb.keyframe_insert('rotation_quaternion', frame=frame)
        if k == 'pelvis':
            pb.location = rest.inverted() @ (pelvis - b.head_local)
            pb.keyframe_insert('location', frame=frame)


def make(name, poses, metres=None):
    animation.action = None
    for pb in arm.pose.bones:
        pb.matrix_basis = Matrix.Identity(4)
    action = bpy.data.actions.new(name)
    animation.action = action
    # Os dedos ficam como em `parado`, meio fechados.
    previous = {}
    for i, (pelvis, turns) in enumerate(poses):
        full = dict(turns)
        for k in order:
            if k not in full:
                parent = arm.data.bones[k].parent.name
                full[k] = full[parent] @ standing[parent].inverted() @ standing[k]
        key((pelvis, full), i + 1, previous)
    if metres:
        action['metros'] = metres
    animation.action = None
    track = animation.nla_tracks.new()
    track.name = name
    track.strips.new(name, 1, action)
    track.mute = True


make('agachar', [lowering(i / 20) for i in range(21)])
make('agachado', [crouched(i / 90) for i in range(91)])
make('agachado_andando', [sneaking(i / FRAMES) for i in range(FRAMES + 1)], METRES)

# Confere o pé de apoio: no mundo, com o corpo avançando METRES por volta, ele não pode sair do lugar.
use(bpy.data.actions['agachado_andando'])
worst = 0.0
for s, offset in (('l', 0), ('r', .5)):
    held = []
    for i in range(FRAMES):
        scene.frame_set(i + 1)
        p = (i / FRAMES - LEAD + offset) % 1
        if p < STANCE:
            ball = arm.pose.bones[f'ball_{s}'].head
            held.append((p, ball.x, ball.y + METRES * p, ball.z))
    for axis in (1, 2, 3):
        worst = max(worst, max(h[axis] for h in held) - min(h[axis] for h in held))
print('PE_DESLIZA_MM', round(worst * 1000, 2))
assert worst < .005

animation.action = None
for pb in arm.pose.bones:
    pb.matrix_basis = Matrix.Identity(4)
for track in animation.nla_tracks:
    track.mute = False
bpy.ops.export_scene.gltf(filepath=target, export_format='GLB', export_extras=True, export_animation_mode='ACTIONS')
