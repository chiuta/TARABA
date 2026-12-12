#!/usr/bin/env python3
"""Check that every image referenced by catalog/*.toml exists in its registry (anonymous pull).
Usage: python3 tools/verify_images.py [catalog_dir]   — exit code 1 if any image is missing."""
import json, sys, tomllib, urllib.request, urllib.error, pathlib

ACCEPT = ",".join(["application/vnd.oci.image.index.v1+json", "application/vnd.docker.distribution.manifest.list.v2+json",
                   "application/vnd.oci.image.manifest.v1+json", "application/vnd.docker.distribution.manifest.v2+json"])

def split(image):
    image = image.split("@")[0]
    tag = "latest"
    last = image.rsplit("/", 1)[-1]
    if ":" in last:
        image, tag = image.rsplit(":", 1)
    parts = image.split("/")
    if "." in parts[0] or ":" in parts[0] or parts[0] == "localhost":
        reg, repo = parts[0], "/".join(parts[1:])
    else:
        reg, repo = "registry-1.docker.io", "/".join(parts) if len(parts) > 1 else "library/" + parts[0]
    if reg in ("docker.io", "index.docker.io"):
        reg = "registry-1.docker.io"
        if "/" not in repo: repo = "library/" + repo
    return reg, repo, tag

def token(reg, repo):
    urls = {"registry-1.docker.io": f"https://auth.docker.io/token?service=registry.docker.io&scope=repository:{repo}:pull",
            "ghcr.io": f"https://ghcr.io/token?scope=repository:{repo}:pull",
            "quay.io": None,
            "lscr.io": f"https://ghcr.io/token?scope=repository:{repo}:pull"}
    u = urls.get(reg)
    if not u: return None
    with urllib.request.urlopen(u, timeout=20) as r:
        return json.load(r).get("token")

def exists(image):
    reg, repo, tag = split(image)
    if reg == "lscr.io": reg = "ghcr.io"          # lscr.io is a redirect to ghcr.io/linuxserver
    t = token(reg, repo)
    req = urllib.request.Request(f"https://{reg}/v2/{repo}/manifests/{tag}", method="HEAD",
                                 headers={"Accept": ACCEPT, **({"Authorization": f"Bearer {t}"} if t else {})})
    try:
        urllib.request.urlopen(req, timeout=20).close(); return True, ""
    except urllib.error.HTTPError as e:
        return False, f"HTTP {e.code}"
    except Exception as e:
        return False, str(e)

bad = 0
for f in sorted(pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "catalog").glob("*.toml")):
    m = tomllib.loads(f.read_text())
    imgs = [m["container"]["image"]] + [v["image"] for v in m.get("variants", []) if v.get("image")]
    imgs += [sv["image"] for sv in m.get("services", [])]
    imgs += [sv["image"] for v in m.get("variants", []) for sv in v.get("services", [])]
    for img in imgs:
        ok, why = exists(img)
        print(("OK   " if ok else "FAIL ") + f"{f.stem:16} {img} {why}")
        bad += not ok
sys.exit(1 if bad else 0)
