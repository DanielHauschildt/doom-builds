import sys
N=int(sys.argv[1]); L=int(sys.argv[2])  # call sites per level, levels
out=["@group(0) @binding(0) var<storage,read_write> b: array<i32>;"]
body=[]
for i in range(60):
    body.append(f"  if (b[(x+{i})&1023] > {i}) {{ x = x*{i+3} + b[(x>>3)&1023]; }} else {{ x = x ^ {i*7}; b[(x+{i*13})&1023] = x; }}")
out.append("fn leaf(a:i32)->i32 { var x=a; for(var k=0;k<4;k++){\n"+"\n".join(body)+"\n}\n return x; }")
prev="leaf"
for l in range(L):
    calls="\n".join(f"  if (b[{j+l}] == {j}) {{ x += {prev}(x+{j}); }}" for j in range(N))
    out.append(f"fn f{l}(a:i32)->i32 {{ var x=a;\n{calls}\n return x; }}")
    prev=f"f{l}"
out.append(f"@compute @workgroup_size(1) fn main() {{ b[0] = {prev}(b[1]); }}")
print("\n".join(out))
