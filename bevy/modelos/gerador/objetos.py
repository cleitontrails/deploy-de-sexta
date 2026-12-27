# O celular e a caneca que aparecem nas mãos do Leo nos gestos, e a conta de onde cada um fica na mão. O
# leo.py os põe no leo.glb, presos por inteiro a um osso; o jogo os acha pelo nome e só os mostra no gesto. O
# gestos.py usa a mesma conta para virar a mão do jeito certo.
import math

import bmesh
import bpy
from mathutils import Matrix, Vector as V

# No eixo da mão: ao longo dos dedos, para fora da palma e na direção do polegar.
PHONE_AT = (.085, .030, .045)
MUG_AT = (.085, .050, .010)
PHONE = (.074, .150, .012)  # largura, comprimento, espessura


def grip(head, side):
    """Os eixos da mão `side` e o punho dela, dados os pontos `head(osso)`: (punho, dedos, palma, polegar)."""
    wrist = head(f'hand_{side}')
    fingers = (head(f'middle_01_{side}') - wrist).normalized()
    thumb = head(f'thumb_01_{side}') - wrist
    thumb = (thumb - fingers * thumb.dot(fingers)).normalized()
    palm = fingers.cross(thumb) * (-1 if side == 'r' else 1)
    return wrist, fingers, palm, thumb


def held(head, side, offset):
    wrist, fingers, palm, thumb = grip(head, side)
    return wrist + fingers * offset[0] + palm * offset[1] + thumb * offset[2]


def material(name, color, glow=0.0, emission=None):
    made = bpy.data.materials.new(name)
    made.use_nodes = True
    made.diffuse_color = (*color, 1)
    bsdf = made.node_tree.nodes.get('Principled BSDF')
    bsdf.inputs['Base Color'].default_value = (*color, 1)
    bsdf.inputs['Roughness'].default_value = 1.0
    bsdf.inputs['IOR'].default_value = 1.05
    bsdf.inputs['Emission Color'].default_value = (*(emission or color), 1)
    bsdf.inputs['Emission Strength'].default_value = glow
    return made


def thing(arm, name, bone, parts):
    """Um objeto com o nome dado, inteiro preso ao osso. `parts` são (material, construtor de malha)."""
    soup = bmesh.new()
    for index, (_, build) in enumerate(parts):
        before = set(soup.faces)
        build(soup)
        for face in set(soup.faces) - before:
            face.material_index = index
    mesh = bpy.data.meshes.new(name)
    soup.to_mesh(mesh)
    soup.free()
    for mat, _ in parts:
        mesh.materials.append(mat)
    made = bpy.data.objects.new(name, mesh)
    bpy.context.scene.collection.objects.link(made)
    made.vertex_groups.new(name=bone).add(range(len(mesh.vertices)), 1.0, 'REPLACE')
    made.parent = arm
    made.modifiers.new('a', 'ARMATURE').object = arm
    return made


def box(centre, axes, size):
    turn = Matrix([[*axes[0]], [*axes[1]], [*axes[2]]]).transposed()
    matrix = Matrix.Translation(centre) @ turn.to_4x4() @ Matrix.Diagonal((*size, 1))
    return lambda soup: bmesh.ops.create_cube(soup, size=1, matrix=matrix)


def tube(centre, axes, radius, length, sides=8):
    turn = Matrix([[*axes[0]], [*axes[1]], [*axes[2]]]).transposed()
    matrix = Matrix.Translation(centre) @ turn.to_4x4()
    return lambda soup: bmesh.ops.create_cone(soup, segments=sides, radius1=radius * .9, radius2=radius,
                                              depth=length, cap_ends=True, matrix=matrix)


def make(arm):
    """O celular na mão direita e a caneca na esquerda, na pose de repouso do esqueleto."""
    def head(bone):
        return arm.data.bones[bone].head_local.copy()

    # o celular: comprido para o lado do polegar, a tela virada para fora da palma
    _, fingers, palm, thumb = grip(head, 'r')
    centre = held(head, 'r', PHONE_AT)
    across = thumb.cross(palm)
    axes = (across, thumb, palm)
    shell = material('celular', (.02, .02, .025))
    screen = material('tela', (.05, .07, .09), glow=1.6, emission=(.35, .55, .75))
    lamp = material('flash', (1, .95, .8), glow=6.0)
    wide, long, thick = PHONE
    thing(arm, 'celular', 'hand_r', [
        (shell, box(centre, axes, PHONE)),
        (screen, box(centre + palm * (thick * .5), axes, (wide * .86, long * .9, .002))),
        # a lâmpada nas costas, na ponta de cima, fora dos dedos
        (lamp, box(centre - palm * (thick * .5) + thumb * (long * .38), axes, (.020, .020, .004))),
    ])
    # de onde o jogo tira o facho da lanterna: um ponto sem malha, preso à mão, na lâmpada
    point = bpy.data.objects.new('facho', None)
    bpy.context.scene.collection.objects.link(point)
    point.parent, point.parent_type, point.parent_bone = arm, 'BONE', 'hand_r'
    bpy.context.view_layer.update()
    point.matrix_world = arm.matrix_world @ Matrix.Translation(centre - palm * thick + thumb * (long * .38))
    # a caneca: de pé na direção do polegar, com a asa para os dedos
    _, fingers, palm, thumb = grip(head, 'l')
    centre = held(head, 'l', MUG_AT)
    side = thumb.cross(fingers).normalized()
    axes = (fingers, side, thumb)
    china = material('louca', (.72, .70, .62), glow=.05)
    coffee = material('cafe', (.06, .03, .015))
    thing(arm, 'caneca', 'hand_l', [
        (china, tube(centre, axes, .042, .105)),
        (coffee, tube(centre + thumb * .0535, axes, .034, .002)),
        (china, box(centre - fingers * .055, axes, (.012, .014, .062))),
    ])
