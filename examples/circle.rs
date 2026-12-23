use vecnim::Path;

fn main() -> std::io::Result<()> {
    let circle = Path::circle(60.0).to_svg();
    let svg = format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 800 300">
  <rect width="800" height="300" fill="#111827"/>
  <path d="{circle}" fill="#38bdf8">
    <animateTransform attributeName="transform" type="translate"
      from="100 150" to="700 150" dur="2s" repeatCount="indefinite"
      calcMode="spline" keyTimes="0;1" keySplines="0.42 0 0.58 1"/>
  </path>
</svg>
"##
    );
    std::fs::write("circle.svg", svg)
}
