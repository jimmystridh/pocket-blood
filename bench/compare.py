"""Compares two builds of the bench program: compare.py RUST_BENCH BLOOD_BENCH WORKLOAD:TIMES:ROUNDS...

Runs them in turn and compares CPU time and instructions, less what preparing costs, so that other
work on the machine disturbs the result little.
"""
import re, statistics, subprocess, sys

BIN = {"rust": sys.argv[1], "blood": sys.argv[2]}

def once(binary, what, times):
    r = subprocess.run(["/usr/bin/time", "-l", binary, what, str(times)], capture_output=True, text=True, check=True)
    grab = lambda pattern: float(re.search(pattern, r.stderr).group(1))
    return {"cpu": grab(r"([\d.]+) user") + grab(r"([\d.]+) sys"), "user": grab(r"([\d.]+) user"), "ins": grab(r"(\d+)\s+instructions retired"),
            "cyc": grab(r"(\d+)\s+cycles elapsed"), "rss": grab(r"(\d+)\s+maximum resident"), "out": r.stdout.split(" ", 2)[2].strip()}

def compare(what, times, rounds):
    runs = {k: {"full": [], "none": []} for k in BIN}
    for _ in range(rounds):
        for k, b in BIN.items():
            runs[k]["none"].append(once(b, what, 0)); runs[k]["full"].append(once(b, what, times[k]))
    outs = {r["out"] for k in BIN for r in runs[k]["full"]}
    print(f"\n{what}: same result: {len(outs) == 1}")
    res = {}
    for k in BIN:
        med = lambda f, part: statistics.median(r[f] for r in runs[k][part])
        low = lambda f, part: min(r[f] for r in runs[k][part])
        n = times[k]
        res[k] = [(med("ins", "full") - med("ins", "none")) / n, (low("cyc", "full") - low("cyc", "none")) / n, (low("cpu", "full") - low("cpu", "none")) / n, (low("user", "full") - low("user", "none")) / n]
        print(f"  {k:5} per pass: {res[k][0]/1e6:12.3f} M instr {res[k][1]/1e6:12.3f} M cycles {res[k][2]*1e3:10.3f} ms CPU ({res[k][3]*1e3:.3f} user)   peak RSS {med('rss','full')/1e6:.1f} MB")
    print(f"  blood/rust: instr {res['blood'][0]/res['rust'][0]:.2f}x  cycles {res['blood'][1]/res['rust'][1]:.2f}x  cpu {res['blood'][2]/res['rust'][2]:.2f}x")

for spec in sys.argv[3:]:
    what, times, rounds = spec.split(":")
    compare(what, {"rust": int(times), "blood": int(times)}, int(rounds))
