"""Write spec/<name>_u.yaml and spec/<name>_propagate.yaml from the spec of the plain function.

Only the name, row, signature and summary change. Run with the plain names as arguments:
python3 -I tools/oracle/gen_specs_u.py chen_1979 haaland
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
ROW = "FLUIDFRICTION-UNCERTAIN-02-PART-2-RUST-U-FUNCTIONS"
U_SIG = (
    "pub fn {n}_u<T: Float>(re: Measured<T>, ed: Measured<T>)"
    " -> Result<Uncertain<T>, UncertainError>"
)
P_SIG = (
    "pub fn {n}_propagate<T: Float>(x: [T; 2], std_dev: [T; 2],"
    " correlation: Option<&[[T; 2]; 2]>) -> Result<Propagated<T, 2>, UncertainError>"
)


def main() -> None:
    """Write the two specs of each plain name given on the command line."""
    for n in sys.argv[1:]:
        plain = (ROOT / "spec" / f"{n}.yaml").read_text()
        for suffix, sig, summary in (
            ("_u", U_SIG, f"First-order uncertainty for {n}."),
            ("_propagate", P_SIG, f"First-order uncertainty for {n}; includes the full gradient."),
        ):
            text = re.sub(r"(?m)^name: .*$", f"name: {n}{suffix}", plain)
            text = re.sub(r"(?m)^row: .*$", f"row: {ROW}", text)
            text = re.sub(r"(?m)^signature: .*$", f'signature: "{sig.format(n=n)}"', text)
            text = re.sub(r"(?m)^summary: .*$", f'summary: "{summary}"', text)
            (ROOT / "spec" / f"{n}{suffix}.yaml").write_text(text)


if __name__ == "__main__":
    main()
