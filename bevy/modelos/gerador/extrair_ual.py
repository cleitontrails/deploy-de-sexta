"""Tira da Universal Animation Library (Quaternius, CC0) os clips que o jogo usa, para `movimentos_ual.npz`.

Uso: python3 extrair_ual.py <UAL1_Standard.glb>. Só lê os números do arquivo. Veja `../FONTES.md`.
"""

import json
import struct
import sys

import numpy as np

CLIPS = ["Idle_Loop", "Walk_Loop", "Walk_Formal_Loop", "Jog_Fwd_Loop", "Sprint_Loop", "Crouch_Idle_Loop", "Crouch_Fwd_Loop"]


def turned(v):
    """Do glTF (Y para cima, olhando para +Z) para o Blender (Z para cima, olhando para -Y)."""
    return np.stack([v[..., 0], -v[..., 2], v[..., 1]], -1)


def times(a, b):
    ax, ay, az, aw = np.moveaxis(a, -1, 0)
    bx, by, bz, bw = np.moveaxis(b, -1, 0)
    return np.stack(
        [aw * bx + ax * bw + ay * bz - az * by, aw * by - ax * bz + ay * bw + az * bx,
         aw * bz + ax * by - ay * bx + az * bw, aw * bw - ax * bx - ay * by - az * bz], -1)


def rotate(q, v):
    u = q[..., :3]
    c = np.cross(u, v)
    return v + 2 * (q[..., 3:] * c + np.cross(u, c))


def main(path):
    raw = open(path, "rb").read()
    size = struct.unpack("<I", raw[12:16])[0]
    g, data = json.loads(raw[20 : 20 + size]), raw[28 + size :]

    def numbers(i):
        a = g["accessors"][i]
        view = g["bufferViews"][a["bufferView"]]
        wide = {"SCALAR": 1, "VEC3": 3, "VEC4": 4}[a["type"]]
        assert a["componentType"] == 5126 and "byteStride" not in view
        start = view.get("byteOffset", 0) + a.get("byteOffset", 0)
        return np.frombuffer(data, "<f4", a["count"] * wide, start).reshape(a["count"], wide)

    nodes = g["nodes"]
    parent = {c: i for i, n in enumerate(nodes) for c in n.get("children", [])}
    order = []

    def visit(i):
        order.append(i)
        for c in nodes[i].get("children", []):
            visit(c)

    for i in g["scenes"][0]["nodes"]:
        visit(i)

    def world(local_t, local_q, count):
        at, turn = {}, {}
        for i in order:
            t, q = local_t[i], local_q[i]
            if i in parent:
                p = parent[i]
                t, q = at[p] + rotate(turn[p], t), times(turn[p], q)
            at[i], turn[i] = np.broadcast_to(t, (count, 3)), np.broadcast_to(q, (count, 4))
        joints = g["skins"][0]["joints"]
        return np.stack([at[j] for j in joints], 1), np.stack([turn[j] for j in joints], 1)

    def rest(count):
        return ({i: np.tile(np.array(n.get("translation", [0, 0, 0]), float), (count, 1)) for i, n in enumerate(nodes)},
                {i: np.tile(np.array(n.get("rotation", [0, 0, 0, 1]), float), (count, 1)) for i, n in enumerate(nodes)})

    def blender(at, turn):
        return turned(at).astype(np.float32), np.concatenate([turned(turn[..., :3]), turn[..., 3:]], -1).astype(np.float32)

    out = {"ossos": np.array([nodes[j]["name"].lower() for j in g["skins"][0]["joints"]])}
    out["repouso_at"], out["repouso_turn"] = (x[0] for x in blender(*world(*rest(1), 1)))
    animations = {a["name"]: a for a in g["animations"]}
    for name in CLIPS:
        a = animations[name]
        long = max(numbers(s["input"])[-1, 0] for s in a["samplers"])
        count = int(round(long * 30))
        # O último instante repete o primeiro: fica de fora.
        when = np.arange(count) / count * long
        local_t, local_q = rest(count)
        for c in a["channels"]:
            s = a["samplers"][c["sampler"]]
            t, v = numbers(s["input"])[:, 0], numbers(s["output"])
            what, node = c["target"]["path"], c["target"]["node"]
            if what == "scale":
                continue
            if what == "rotation":
                v = v.copy()
                for k in range(1, len(v)):
                    if v[k] @ v[k - 1] < 0:
                        v[k] = -v[k]
            got = np.stack([np.interp(when, t, v[:, k]) for k in range(v.shape[1])], 1)
            if what == "rotation":
                got /= np.linalg.norm(got, axis=1, keepdims=True)
            (local_q if what == "rotation" else local_t)[node] = got
        out[f"{name}.at"], out[f"{name}.turn"] = blender(*world(local_t, local_q, count))
        out[f"{name}.segundos"] = np.float32(long)
        print(f"{name}: {long:.3f} s, {count} quadros")
    np.savez_compressed("movimentos_ual.npz", **out)


if __name__ == "__main__":
    main(sys.argv[1])
