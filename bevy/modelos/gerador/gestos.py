# Os gestos do Leo, feitos por código sobre o esqueleto dele: tirar o celular para iluminar e para ler, beber o
# café, mancar ferido e entrar embaixo de uma mesa. Lê ../leo.glb.
#   blender -b --factory-startup --python-exit-code 1 -P gestos.py -- --dados            (grava movimentos_gestos.npz)
#   blender -b --factory-startup --python-exit-code 1 -P gestos.py -- pasta [clip...]    (prévias de frente e de lado)
# Depois do --dados, rodar leo.py para `leo`.
import math
import os
import sys

import bpy
import numpy as np
from mathutils import Matrix, Quaternion, Vector as V

args = sys.argv[sys.argv.index('--') + 1:]
here = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, here)
import objetos  # noqa: E402

out = None if args[0] == '--dados' else os.path.abspath(args[0])
wanted = args[1:]
FPS = 12
UP = V((0, 0, 1))
SIDES = (('l', -1), ('r', 1))

bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
scene.render.fps = 30
bpy.ops.import_scene.gltf(filepath=os.path.join(here, '../leo.glb'))
arm = next(o for o in bpy.data.objects if o.type == 'ARMATURE')
body = next(o for o in bpy.data.objects if o.type == 'MESH' and o.name.startswith('corpo'))
animation = arm.animation_data
for track in animation.nla_tracks:
    track.mute = True
arm.rotation_mode = 'XYZ'


def use(name, frame):
    action = bpy.data.actions[name]
    animation.action = action
    animation.action_slot = action.slots[0]
    scene.frame_set(int(frame), subframe=frame % 1)
    bpy.context.view_layer.update()


# A base de cada pose é o primeiro quadro de `parado`.
use('parado', bpy.data.actions['parado'].frame_range[0])
BASE = {b.name: b.matrix_basis.copy() for b in arm.pose.bones}
animation.action = None


def update():
    bpy.context.view_layer.update()


def at(bone):
    return arm.matrix_world @ arm.pose.bones[bone].head


forward, right, origin = V((0, 1, 0)), V((1, 0, 0)), V((0, 0, 0))


def reset(heading=0.0, x=0.0, y=0.0):
    """De volta a `parado`, virado `heading` graus para a esquerda dele e deslocado."""
    global forward, right, origin
    angle = math.radians(heading)
    forward = V((-math.sin(angle), math.cos(angle), 0))
    right = forward.cross(UP)
    origin = V((x, y, 0))
    arm.location = origin
    arm.rotation_euler = (0, 0, angle)
    for b in arm.pose.bones:
        b.matrix_basis = BASE[b.name].copy()
    update()


def place(side, fwd, height):
    return origin + right * side + forward * fwd + UP * height


reset()
REST = {n: at(n).copy() for n in ('pelvis', 'foot_l', 'foot_r', 'ball_l', 'ball_r')}


def turn(bone, quaternion):
    """Gira o osso (e o que vem depois dele) em torno da cabeça dele, em eixos do mundo."""
    pb, world = arm.pose.bones[bone], arm.matrix_world
    head = at(bone)
    m = Matrix.Translation(head) @ quaternion.to_matrix().to_4x4() @ Matrix.Translation(-head) @ world @ pb.matrix
    pb.matrix = world.inverted() @ m
    update()


def aim(bone, child, target):
    turn(bone, (at(child) - at(bone)).rotation_difference(target - at(bone)))


def limb(upper, lower, end, target, pole):
    """Cinemática inversa de dois ossos; `pole` é para onde o cotovelo ou o joelho aponta."""
    root = at(upper)
    a = (at(lower) - root).length
    b = (at(end) - at(lower)).length
    line = target - root
    d = max(abs(a - b) + .01, min(line.length, (a + b) * .998))
    axis = line.normalized()
    bend = (pole - axis * pole.dot(axis)).normalized()
    along = (a * a - b * b + d * d) / (2 * d)
    joint = root + axis * along + bend * math.sqrt(max(a * a - along * along, 0))
    aim(upper, lower, joint)
    aim(lower, end, root + axis * d)


def pitch(degrees):
    """Positivo inclina para a frente."""
    return Quaternion(right, math.radians(-degrees))


def torso(pelvis, lean=0.0, roll=0.0, twist=0.0, nod=0.0):
    """`pelvis` é o lugar do quadril (lado, frente, altura); `roll` positivo cai para a direita dele."""
    pb, world = arm.pose.bones['pelvis'], arm.matrix_world
    m = (world @ pb.matrix).copy()
    m.translation = place(*pelvis)
    pb.matrix = world.inverted() @ m
    update()
    for bone in ('spine_01', 'spine_02', 'spine_03'):
        turn(bone, Quaternion(UP, math.radians(twist / 3)) @ Quaternion(forward, math.radians(roll / 3)) @ pitch(lean / 3))
    for bone in ('neck_01', 'head'):
        turn(bone, pitch(nod / 2))


def nod(degrees):
    """A cabeça para baixo (positivo) ou para cima, sem mexer no resto."""
    for bone in ('neck_01', 'head'):
        turn(bone, pitch(degrees / 2))


def keep_foot(side, target, pole, heel=0.0):
    """Leva o tornozelo até `target`, com o pé virado como em `parado` e o calcanhar `heel` graus no ar."""
    foot, ball = f'foot_{side}', f'ball_{side}'
    keep = Quaternion(UP, arm.rotation_euler.z) @ FOOT_TURN[side]
    ball_keep = Quaternion(UP, arm.rotation_euler.z) @ BALL_TURN[side]
    limb(f'thigh_{side}', f'calf_{side}', foot, target, pole)
    now = (arm.matrix_world @ arm.pose.bones[foot].matrix).to_quaternion()
    turn(foot, pitch(heel) @ keep @ now.inverted())
    now = (arm.matrix_world @ arm.pose.bones[ball].matrix).to_quaternion()
    turn(ball, ball_keep @ now.inverted())


reset()
FOOT_TURN = {s: (arm.matrix_world @ arm.pose.bones[f'foot_{s}'].matrix).to_quaternion() for s, _ in SIDES}
BALL_TURN = {s: (arm.matrix_world @ arm.pose.bones[f'ball_{s}'].matrix).to_quaternion() for s, _ in SIDES}


def planted(side_x, fwd, heel, side, lift=0.0):
    """O tornozelo de um pé com a planta em `fwd` e o calcanhar levantado `heel` graus, girando na ponta."""
    along = REST[f'ball_{side}'] - REST[f'foot_{side}']
    ankle_z = REST[f'foot_{side}'].z
    ball = place(side_x, fwd + along.y, ankle_z + along.z + lift)
    arm_axis = pitch(heel)
    return ball - arm_axis @ (forward * along.y + right * along.x + UP * along.z)


def hand(side, wrist, pole, fingers=None, thumb=None):
    """Leva o punho até `wrist`; com `fingers` e `thumb`, vira a mão para eles."""
    limb(f'upperarm_{side}', f'lowerarm_{side}', f'hand_{side}', wrist, pole)
    if fingers is None:
        return
    _, f0, p0, t0 = objetos.grip(at, side)
    f1 = fingers.normalized()
    t1 = (thumb - f1 * thumb.dot(f1)).normalized()

    def frame(f, t):
        return Matrix((f, t, f.cross(t))).transposed()

    turn(f'hand_{side}', (frame(f1, t1) @ frame(f0, t0).transposed()).to_quaternion())
    # metade do giro da mão fica no antebraço seria o certo; com esta malha de poucos pontos não se nota


def smooth(t):
    t = min(max(t, 0.0), 1.0)
    return t * t * (3 - 2 * t)


def curve(keys, t):
    """Interpola [(quando, valores...)] com entrada e saída suaves."""
    if t <= keys[0][0]:
        return keys[0][1:]
    for a, b in zip(keys, keys[1:]):
        if t <= b[0]:
            k = smooth((t - a[0]) / (b[0] - a[0]))
            return tuple(x + (y - x) * k for x, y in zip(a[1:], b[1:]))
    return keys[-1][1:]


def lerp_hand(side, keys, t, pole):
    """`keys` são (quando, punho, dedos, polegar) no lugar do corpo; `punho` None é onde a mão já está."""
    reset_at = at(f'hand_{side}').copy()
    _, f0, _, t0 = objetos.grip(at, side)

    def resolve(key):
        when, wrist, fingers, thumb = key
        if wrist is None:
            return (when, *reset_at, *f0, *t0)
        world = lambda v: right * v[0] + forward * v[1] + UP * v[2]
        return (when, *place(*wrist), *world(fingers), *world(thumb))

    values = curve([resolve(k) for k in keys], t)
    hand(side, V(values[0:3]), pole, V(values[3:6]), V(values[6:9]))


# ---------------------------------------------------------------- o celular (mão direita)

# Onde a mão pega o aparelho no bolso da frente.
POCKET = ((.215, .045, .90), (-.1, .15, -1), (-.2, 1, .15))
# De lanterna: à frente e um pouco para fora, para aparecer por trás; a tela para ele, a lâmpada para a frente.
TORCH = ((.285, .37, 1.20), (-1, .15, 0), (0, .2, 1))
# De leitura: diante do peito, a tela para os olhos.
READ = ((.17, .25, 1.24), (-1, .1, .12), (0, .55, .83))


def draw_out(goal, t):
    pole = right * .9 - forward * .7 - UP * .5
    lerp_hand('r', [(0, None, None, None), (.35, *POCKET), (1, *goal)], t, pole)


def light(t):
    reset()
    draw_out(TORCH, t)


def read(t):
    reset()
    draw_out(READ, t)
    nod(30 * smooth((t - .3) / .7))


# ---------------------------------------------------------------- o café (mão esquerda)

DRINK_SECONDS = 1.4  # o de rust/src/world/pack.rs
AT_CHEST = ((-.14, .24, 1.20), (1, .25, 0), (0, 0, 1))


def drink(t):
    """`t` de 0 a 1: da cintura ao peito, à boca, vira, e desce."""
    reset()
    # a boca, do osso da cabeça
    mouth = at('head') + forward * .10 + UP * .015
    tip = curve([(0, 0.0), (.28, 0.0), (.45, 35.0), (.70, 62.0), (.82, 20.0), (1, 0.0)], t)[0]
    near = curve([(0, 0.0), (.14, 0.0), (.40, 1.0), (.74, 1.0), (.92, 0.0), (1, 0.0)], t)[0]
    nod(-14 * tip / 62)
    mouth = at('head') + forward * .10 + UP * (.015 + .02 * tip / 62)
    up = UP * math.cos(math.radians(tip)) - forward * math.sin(math.radians(tip))
    fingers = right * 1.0 + forward * .12
    # o punho que deixa a borda da caneca na boca
    palm = fingers.normalized().cross(up).normalized()
    if palm.dot(-forward) < 0:
        palm = -palm
    drinking = mouth + forward * .042 - up * .055 - fingers.normalized() * objetos.MUG_AT[0] \
        - palm * objetos.MUG_AT[1] - up * objetos.MUG_AT[2]
    chest = place(*AT_CHEST[0])
    low = place(-.24, .16, 1.02)
    base = chest.lerp(low, smooth(1 - t / .14) if t < .14 else smooth((t - .86) / .14))
    wrist = base.lerp(drinking, near)
    pole = -right * .8 - UP * .8 - forward * .1
    hand('l', wrist, pole, fingers, up)


# ---------------------------------------------------------------- mancar (perna direita)

# Metros por volta: os mesmos do jogo em passos.rs. O pé são recua a volta inteira de apoio; o ferido, pouco.
LIMP_WALK, LIMP_RUN = 1.75, 3.0


def lead_of(clip):
    """Em que ponto da volta o pé esquerdo está mais à frente, para as misturas com o passo não brigarem."""
    first, last = bpy.data.actions[clip].frame_range
    gaps = []
    for i in range(40):
        reset()
        use(clip, first + (last - first) * i / 40)
        gaps.append(at('foot_l').y - at('foot_r').y)
    animation.action = None
    return gaps.index(max(gaps)) / 40


LEAD = {'mancando': lead_of('andando'), 'mancando_correndo': lead_of('correndo')}
GAITS = {
    # metros, apoio (são, ferido), quando o ferido pisa, altura do quadril, tronco, arrasto
    'mancando': dict(metres=LIMP_WALK, stance=(.60, .46), hurt_at=.54, hips=.905, lean=15, roll=9, lift=(.11, .035)),
    'mancando_correndo': dict(metres=LIMP_RUN, stance=(.32, .22), hurt_at=.54, hips=.87, lean=24, roll=11,
                              lift=(.20, .09)),
}


def foot_at(g, phase, side):
    """(avanço da planta, calcanhar, altura do pé, apoiado) de um pé na fase da volta."""
    stance = g['stance'][0 if side == 'l' else 1]
    offset = 0 if side == 'l' else g['hurt_at']
    p = (phase - offset) % 1
    travel = g['metres'] * stance
    middle = .0 if side == 'l' else .03
    if p < stance:
        u = p / stance
        heel = 34 * max(0, (u - .65) / .35) ** 2 if side == 'l' else 8 * max(0, (u - .7) / .3)
        return middle + travel * (.5 - u), heel, 0.0, True
    u = (p - stance) / (1 - stance)
    y0, y1 = -travel / 2, travel / 2
    speed = -g['metres'] * (1 - stance)
    y = ((2 * u ** 3 - 3 * u ** 2 + 1) * y0 + (u ** 3 - 2 * u ** 2 + u) * speed
         + (-2 * u ** 3 + 3 * u ** 2) * y1 + (u ** 3 - u ** 2) * speed)
    lift = g['lift'][0 if side == 'l' else 1] * math.sin(math.pi * u) ** 2
    end = 34 if side == 'l' else 8
    return middle + y, end * (1 - smooth(u * 1.6)), lift, False


def clutch():
    """A mão direita aperta o lado do corpo."""
    side = at('spine_01') + right * .175 + forward * .085 + UP * .03
    hand('r', side, right - forward * .5 + UP * .1, -right * .7 + forward * .2 - UP * .6, forward * .6 + UP)


def limp(name, phase):
    g = GAITS[name]
    reset()
    # A fase 0 é a do passo do jogo: o pé esquerdo está mais à frente quando o de `andando` também está.
    p = (phase - LEAD[name]) % 1
    # O corpo despenca em cima da perna ferida e passa o resto do tempo na sã.
    on_hurt = math.sin(math.pi * min(max((p - g['hurt_at']) / g['stance'][1], 0), 1))
    on_good = math.sin(math.pi * min(p / g['stance'][0], 1))
    hips = g['hips'] + .028 * on_good - .065 * on_hurt
    feet = {s: foot_at(g, p, s) for s, _ in SIDES}
    # Onde a perna não alcança, o quadril desce.
    for s, sign in SIDES:
        y, _, lift, _ = feet[s]
        leg = (at(f'calf_{s}') - at(f'thigh_{s}')).length + (at(f'foot_{s}') - at(f'calf_{s}')).length
        flat = abs(y - .04)
        hips = min(hips, REST[f'foot_{s}'].z + lift + math.sqrt(max((.995 * leg) ** 2 - flat ** 2, .04))
                   + (REST['pelvis'].z - at(f'thigh_{s}').z))
    sway = -.045 * on_good + .02 * on_hurt
    torso((sway, -.04, hips), lean=g['lean'] + 6 * on_hurt, roll=g['roll'] * on_hurt - 3 * on_good,
          twist=7 * math.cos(math.tau * p), nod=2 - 4 * on_hurt)
    for s, sign in SIDES:
        y, heel, lift, _ = feet[s]
        keep_foot(s, planted(sign * .13, y - .04, heel, s, lift), forward + right * sign * .12, heel)
    clutch()
    swing = math.cos(math.tau * p)
    shoulder = at('upperarm_l')
    wide = .20 + .10 * on_hurt
    hand('l', shoulder - right * wide - UP * (.52 - .14 * on_hurt) + forward * (.04 - .2 * swing),
         -forward - right * .5)


def limp_still():
    reset()
    torso((-.05, -.04, .945), lean=17, roll=-4, nod=8)
    keep_foot('l', planted(-.14, .03, 0, 'l'), forward - right * .1)
    keep_foot('r', planted(.19, -.02, 20, 'r'), forward - right * .15, 20)
    clutch()


# ---------------------------------------------------------------- embaixo da mesa

# O vão de uma mesa tem 0,71 m. Sentado no chão, dobrado sobre os joelhos, o Leo vira-se de lado: o comprido
# do corpo corre pela largura da mesa, com o quadril para o lado do gaveteiro.
HIDDEN_TOP = .66


def basis_of(clip):
    """A pose do primeiro quadro de um clip que o leo.glb já tem, osso a osso."""
    reset()
    use(clip, bpy.data.actions[clip].frame_range[0])
    found = {b.name: b.matrix_basis.copy() for b in arm.pose.bones}
    animation.action = None
    return found


def curled():
    """Sentado no chão, os joelhos para cima, dobrado sobre eles e com os braços em volta das canelas."""
    reset()
    torso((.0, -.13, .155), lean=62, nod=34)
    for side, sign in SIDES:
        keep_foot(side, place(sign * .15, .26 if side == 'l' else .21, REST[f'foot_{side}'].z),
                  forward + right * sign * .2 + UP * .7)
    for side, sign in SIDES:
        knee = at(f'calf_{side}')
        shin = knee.lerp(at(f'foot_{side}'), .35) + forward * .07 - right * sign * .02
        hand(side, shin, right * sign * .5 + UP * .2 - forward * .6)
    return {b.name: b.matrix_basis.copy() for b in arm.pose.bones}


CROUCHED, CURLED = basis_of('agachado'), curled()


def under_desk(k):
    """O caminho todo: até 0,6 ele passa de agachado a encolhido, de frente para fora; de 0,6 a 1 vira-se de lado
    lá dentro."""
    turned = smooth((k - .6) / .4)
    s = smooth(k / .6)
    # virado para a direita dele, que na mesa é o lado oposto ao gaveteiro
    reset(-90 * turned, 0, .09 * turned)
    for b in arm.pose.bones:
        (l0, q0, _), (l1, q1, _) = CROUCHED[b.name].decompose(), CURLED[b.name].decompose()
        b.matrix_basis = Matrix.LocRotScale(l0.lerp(l1, s), q0.slerp(q1, s), None)
    update()
    # No meio do caminho a mistura dos ossos afundaria um joelho no chão: o corpo sobe o que faltar.
    arm.location.z -= min(posed_mesh()[:, 2].min(), 0.0)
    update()


def curled_up():
    under_desk(1.0)


BREATH = 36  # poses de uma respiração: três segundos


def breathing(i):
    """Encolhido e parado, as costas sobem e descem um pouco."""
    curled_up()
    full = .5 - .5 * math.cos(math.tau * i / BREATH)
    for bone, degrees in (('spine_01', -2.5), ('spine_03', -2.0), ('neck_01', 3.0)):
        b = arm.pose.bones[bone]
        b.matrix_basis = b.matrix_basis @ Matrix.Rotation(math.radians(degrees * full), 4, 'X')
    update()


# ---------------------------------------------------------------- os clips

PATHS = 13
CYCLE = 24
CLIPS = {
    # nome: (poses, metros por volta)
    'iluminar': ([lambda i=i: light(i / (PATHS - 1)) for i in range(PATHS)], None),
    'ler': ([lambda i=i: read(i / (PATHS - 1)) for i in range(PATHS)], None),
    'beber': ([lambda i=i: drink(i / round(DRINK_SECONDS * FPS)) for i in range(round(DRINK_SECONDS * FPS) + 1)], None),
    'mancando_parado': ([limp_still, limp_still], None),
    'mancando': ([lambda i=i: limp('mancando', i / CYCLE) for i in range(CYCLE + 1)], LIMP_WALK),
    'mancando_correndo': ([lambda i=i: limp('mancando_correndo', i / CYCLE) for i in range(CYCLE + 1)], LIMP_RUN),
    'esconder': ([lambda i=i: under_desk(i / (PATHS + 3)) for i in range(PATHS + 4)], None),
    'escondido': ([lambda i=i: breathing(i) for i in range(BREATH + 1)], None),
}


def sample():
    """A pose como o leo.py a grava: o giro de cada osso desde o repouso, em eixos do mundo, e onde está o quadril."""
    world = arm.matrix_world
    turns = [(world @ arm.pose.bones[n].matrix).to_quaternion()
             @ arm.data.bones[n].matrix_local.to_quaternion().inverted() for n in NAMES]
    return [tuple(q) for q in turns], tuple(at('pelvis'))


def posed_mesh():
    posed = body.evaluated_get(bpy.context.evaluated_depsgraph_get())
    matrix = posed.matrix_world
    return np.array([matrix @ v.co for v in posed.data.vertices])


def check_planted():
    """O pé apoiado não pode sair do lugar, com o corpo avançando os metros da volta."""
    for name, g in GAITS.items():
        for side, offset in (('l', 0), ('r', g['hurt_at'])):
            held = []
            for i in range(CYCLE):
                limp(name, i / CYCLE)
                p = (i / CYCLE - LEAD[name] - offset) % 1
                if p < g['stance'][0 if side == 'l' else 1]:
                    toe = at(f'ball_{side}')
                    held.append((toe.x, toe.y + g['metres'] * p, toe.z))
            worst = max(max(h[a] for h in held) - min(h[a] for h in held) for a in range(3))
            print('PE_DESLIZA_MM', name, side, round(worst * 1000, 1))
            assert worst < .012, (name, side, worst)


NAMES = [b.name for b in arm.data.bones]
if out is None:
    data = {'ossos': np.array(NAMES)}
    for clip, (poses, metres) in CLIPS.items():
        frames = []
        for pose in poses:
            pose()
            frames.append(sample())
        data[f'{clip}|giros'] = np.array([f[0] for f in frames], dtype=np.float32)
        data[f'{clip}|quadril'] = np.array([f[1] for f in frames], dtype=np.float32)
        if metres:
            data[f'{clip}|metros'] = np.float32(metres)
    check_planted()
    for pose, what in ((curled_up, 'escondido'), (lambda: under_desk(.6), 'entrando')):
        pose()
        points = posed_mesh()
        print('CAIXA', what, 'x', points[:, 0].min().round(2), points[:, 0].max().round(2),
              'y', points[:, 1].min().round(2), points[:, 1].max().round(2), 'topo', points[:, 2].max().round(2))
    np.savez_compressed(os.path.join(here, 'movimentos_gestos.npz'), **data)
    print('PRONTO movimentos_gestos.npz')
    sys.exit(0)


# ---------------------------------------------------------------- fotos
floor = bpy.data.meshes.new('chao')
floor.from_pydata([(-3, -3, -.012), (3, -3, -.012), (3, 3, -.012), (-3, 3, -.012)], [], [(0, 1, 2, 3)])
scene.collection.objects.link(bpy.data.objects.new('chao', floor))
scene.render.engine = 'BLENDER_WORKBENCH'
scene.view_settings.view_transform = 'Standard'
shading = scene.display.shading
shading.light, shading.color_type = 'STUDIO', 'TEXTURE'
shading.show_specular_highlight = False
scene.display.render_aa = '5'
world = bpy.data.worlds.new('w')
world.color = (.35, .36, .38)
scene.world = world
camera = bpy.data.cameras.new('c')
camera.type, camera.ortho_scale = 'ORTHO', 2.2
eye = bpy.data.objects.new('c', camera)
scene.collection.objects.link(eye)
scene.camera = eye
scene.render.resolution_x, scene.render.resolution_y = 300, 440
SHOWN = {'celular': ('iluminar', 'ler'), 'caneca': ('beber',)}


def look(degrees):
    """0 é de frente; 90, do lado direito dele."""
    a = math.radians(degrees)
    offset = V((math.sin(a), math.cos(a), 0)) * 6 + UP * .5
    eye.location = V((0, 0, .98)) + offset
    eye.rotation_euler = (-offset).to_track_quat('-Z', 'Y').to_euler()


def load(path):
    image = bpy.data.images.load(path)
    w, h = image.size
    pixels = np.array(image.pixels[:], dtype=np.float32).reshape(h, w, 4)
    bpy.data.images.remove(image)
    return pixels


os.makedirs(out, exist_ok=True)
for clip, (poses, _) in CLIPS.items():
    if wanted and clip not in wanted:
        continue
    for o in bpy.data.objects:
        if o.type == 'MESH' and o.name != 'chao':
            o.hide_render = o is not body and clip not in SHOWN.get(o.name, ())
    count = len(poses)
    picks = sorted({round(k * (count - 1) / 7) for k in range(8)})
    rows = []
    for view in (20, 90):
        tiles = []
        for i in picks:
            poses[i]()
            look(view)
            path = os.path.join(out, '_q.png')
            scene.render.filepath = path
            bpy.ops.render.render(write_still=True)
            tiles.append(load(path))
            os.remove(path)
        rows.append(np.hstack(tiles))
    sheet = np.vstack(rows[::-1])
    image = bpy.data.images.new(clip, sheet.shape[1], sheet.shape[0], alpha=True)
    image.pixels = sheet.ravel()
    image.filepath_raw, image.file_format = os.path.join(out, f'{clip}.png'), 'PNG'
    image.save()
    print('PRONTO', clip)
