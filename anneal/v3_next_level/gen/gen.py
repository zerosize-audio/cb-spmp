"""Emit anneal/v3_next_level/Proof.lean.

The captured MIR of `v3_next_level` executes to a symbolic tree with 20 return paths
(`gen/tree.lean`, printed from `symExecTreeV2` with `BitVec.ofFin` literals written as
`BitVec.ofNat 128 N`; `hExec` in the output checks it is that tree by `rfl`). This script walks
the tree and writes, for every split and every leaf, the explicit proof term: each side
obligation's value and its type check, each branch condition's value, and at each leaf the
equation with the reference function `nlR`. Lemma statements are in `head.lean`, and the
adequacy and contract steps are in `tail.lean`.

Usage (from anneal/v3_next_level): python3 gen/gen.py > Proof.lean
"""
import re, sys, os
D = os.path.dirname(os.path.abspath(__file__))
src = open(os.path.join(D, 'tree.lean')).read()
toks = re.findall(r'\(|\)|\[|\]|,|[^\s()\[\],]+', src)
pos = 0
def app():
    global pos
    items = []
    while pos < len(toks) and toks[pos] not in (')', ']', ','):
        items.append(term())
    return items[0] if len(items) == 1 else items
def term():
    global pos
    t = toks[pos]
    if t == '(':
        pos += 1; a = app(); assert toks[pos] == ')'; pos += 1; return a
    if t == '[':
        pos += 1; out = []
        if toks[pos] != ']':
            out.append(app())
            while toks[pos] == ',':
                pos += 1; out.append(app())
        assert toks[pos] == ']'; pos += 1; return ('list', out)
    pos += 1; return t
tree = app(); assert pos == len(toks)
M32 = '4294967296'; MU = '18446744073709551616'
ARGS = [('u32', 'L'), ('u32', 'M'), ('bool', 'F'), ('bool', 'C')]

def lv(kind, v):
    return {'u32': f'(u32Val {v})', 'usize': f'(usizeVal {v})', 'bool': f'(Val.bool {v})'}[kind]

def value(sv):
    """(kind, value expr, proof of sv.evalFrom args base = some (lv kind value))"""
    h = sv[0]
    if h == 'SymValV2.arg':
        k, v = ARGS[int(sv[1])]
        return k, v, 'rfl'
    if h == 'SymValV2.conc':
        sc = sv[1][1]          # ['ScalarVal.mk', width, signed, ['BitVec.ofNat','128',N]]
        w, n = sc[1], sc[3][2]
        return ('u32' if w == 'IntWidth.i32' else 'usize'), n, 'rfl'
    if h == 'SymValV2.binOp':
        op, l, r = sv[1], sv[2], sv[3]
        kl, vl, pl = value(l); kr, vr, pr = value(r)
        ev = f'(evB (lv := {lv(kl, vl)}) (rv := {lv(kr, vr)}) {pl} {pr})'
        bl = f'(by omega : {vl} < {M32})'; br = f'(by omega : {vr} < {M32})'
        if op == 'BinOp.gt':
            return 'bool', f'(decide ({vl} > {vr}))', f'({ev}.trans (gt32 {bl} {br}))'
        if op == 'BinOp.lt':
            return 'bool', f'(decide ({vl} < {vr}))', f'({ev}.trans (lt32 {bl} {br}))'
        if op == 'BinOp.add':
            return 'u32', f'(({vl} + {vr}) % {M32})', f'({ev}.trans (add32 {bl} {br}))'
        if op == 'BinOp.sub':
            return 'u32', f'(({vl} + ({M32} - {vr})) % {M32})', f'({ev}.trans (sub32 {bl} {br}))'
        if op == 'BinOp.shl':
            assert kl == 'usize' and vl == '1'
            return 'usize', f'(Nat.shiftLeft 1 ({vr} % 64) % {MU})', f'({ev}.trans (shl1 {br}))'
    raise ValueError(sv)

def ck(k, v):
    return {'u32': f'ck32 (by omega : {v} < {M32})',
            'usize': f'ckU (by omega : {v} < {MU})', 'bool': 'ckB _'}[k]

def struct_ev(sv):
    a, b = sv[2][1]
    (ka, va, pa), (kb, vb, pb) = value(a), value(b)
    return va, vb, f'(evStruct (va := {lv(ka, va)}) (vb := {lv(kb, vb)}) {pa} {pb})'

def obligation(o):
    assert o[0] == 'SymObligationV2.checkVal', o
    sv = o[1]
    if sv[0] == 'SymValV2.structVal':
        va, vb, p = struct_ev(sv)
        return f'⟨_, {p}, ckStruct (by omega : {va} < {M32}) (by omega : {vb} < {MU})⟩'
    k, v, p = value(sv)
    return f'⟨_, {p}, {ck(k, v)}⟩'

def obs(lst):
    assert lst[0] == 'list'
    return '⟨' + ',\n    '.join([obligation(o) for o in lst[1]] + ['trivial']) + '⟩'

cnt = [0]
def node(t):
    if t[0] == 'SymTreeV2.splitBool':
        cond, ob, tf, tt = t[1], t[2], t[3], t[4]
        k, v, p = value(cond)
        cnt[0] += 1; h = f'h{cnt[0]}'
        if cond[0] == 'SymValV2.arg':
            f_ = f'fun {h} => by subst {h}; exact\n{node(tf)}'
            t_ = f'fun {h} => by subst {h}; exact\n{node(tt)}'
        else:
            f_ = f'fun {h} => have {h} := of_decide_eq_false {h}\n{node(tf)}'
            t_ = f'fun {h} => have {h} := of_decide_eq_true {h}\n{node(tt)}'
        return f'(hsplit (c := {v}) {obs(ob)}\n {p}\n ({f_})\n ({t_}))'
    if t[0] == 'SymTreeV2.ret':
        va, vb, p = struct_ev(t[2])
        return (f'(hret hCM {obs(t[3])}\n {p}\n'
                f' (post_of (v := {va}) (by simp only [nlR, lvlOf, capOf]; (repeat\' split) <;> omega) (by omega)))')
    raise ValueError(t[0])

body = node(tree)
tree_src = src
out = open(os.path.join(D, 'head.lean')).read()
out += 'set_option maxRecDepth 100000\n\nabbrev nlTree : SymTreeV2 :=\n' + tree_src + '\n\n'
out += '''theorem hExec : symExecTreeV2 Captured.body_0 SymCutConfigV2.empty 200
    (initSymFrameV2 0 Captured.body_0) [] = .ok nlTree := rfl

theorem holds (L M : Nat) (F C : Bool) (hL : L < 4294967296) (hM : M < 4294967296)
    (cm : CallerMemory) (hCM : validCallerMemory cm = true) :
    SymTreeHoldsV2 (entryProgForBody Captured.program 0)
      ⟨[u32Val L, u32Val M, .bool F, .bool C], cm⟩ (fun o => o = nlOut L M F C cm)
      (fun _ _ _ => False) (fun _ _ _ _ _ _ => False) nlTree :=
'''
out += body + '\n\n'
out += open(os.path.join(D, 'tail.lean')).read()
out = re.sub(r'(?<![\w.])u32Val', 'Spec.u32Val', out)
sys.stdout.write(out)
