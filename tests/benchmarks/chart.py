"""Draw the same per-program comparison in both GitHub themes."""

from html import escape

THEMES = {
    "light": ("#ffffff", "#191919", "#595959", "#e15717", "#7b838d", "#e8ebee"),
    "dark": ("#0d1117", "#f0f3f6", "#b0bac5", "#ff8748", "#919dab", "#292f37"),
}


def unit(suite):
    return "µs" if suite == "short" else "ms"


def duration(ns, suite):
    return f"{ns / 1e3:,.2f}" if suite == "short" else f"{ns / 1e6:,.3f}"


def draw(rows, revision, host, theme, mode, suite):
    background, ink, muted, orange, gray, line = THEMES[theme]
    width, top, step = 940, 118, 40
    height = top + step * len(rows) + 12
    label = f"{mode}  /  {suite.title()} programs"
    parts = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {width} {height}" role="img" '
        'font-family="system-ui, -apple-system, Segoe UI, sans-serif">',
        f"<title>{label}. Median wall time in {unit(suite)}. Lower is faster.</title>",
        f'<rect width="{width}" height="{height}" rx="10" fill="{background}"/>',
    ]

    def text(x, y, words, color=muted, size=14, weight=400, anchor="start"):
        parts.append(
            f'<text x="{x}" y="{y}" fill="{color}" font-size="{size}" font-weight="{weight}" '
            f'text-anchor="{anchor}">{escape(words)}</text>'
        )

    def bar(x, y, length, color, h=8):
        parts.append(f'<rect x="{x}" y="{y}" width="{length:.2f}" height="{h}" rx="2" fill="{color}"/>')

    text(20, 31, label, ink, 20, 650)
    text(920, 31, f"turbofuck {revision[:7]}   ·   {host}", anchor="end")
    text(20, 57, f"Median time in {unit(suite)}, lower is faster. Each pair has its own scale. "
                 "Only matching output counts.")
    text(20, 95, "Program", ink, weight=600)
    bar(252, 85, 12, orange, 12)
    text(272, 95, "turbofuck", ink, weight=600)
    bar(388, 85, 12, gray, 12)
    text(408, 95, "Fastest rival", ink, weight=600)
    text(672, 95, "turbofuck", ink, weight=600, anchor="end")
    text(784, 95, "Rival", ink, weight=600, anchor="end")
    text(808, 95, "Interpreter", ink, weight=600)
    for i, (program, own, rival, other) in enumerate(rows):
        y = top + i * step
        parts.append(f'<path d="M20 {y-7}H920" stroke="{line}"/>')
        text(20, y + 18, program, ink, 14, 500)
        if other is None:
            text(252, y + 18, "No rival matched")
            text(672, y + 18, duration(own, suite), ink, anchor="end")
            continue
        scale = 302 / max(own, other)
        bar(252, y + 3, own * scale, orange)
        bar(252, y + 15, other * scale, gray)
        text(672, y + 18, duration(own, suite), ink, weight=700 if own <= other else 400, anchor="end")
        text(784, y + 18, duration(other, suite), ink, weight=700 if other <= own else 400, anchor="end")
        text(808, y + 18, rival)
    return "\n".join([*parts, "</svg>"]) + "\n"


if __name__ == "__main__":
    raise SystemExit("Run tests/benchmarks/report.py to update the charts and tables together.")
