# Liam Abourousse Portfolio

Brutalist single-page portfolio for Liam Abourousse.

The site presents Liam's work as a software, data and applied AI engineer: data engineering at the SGAE (French Prime Minister's services), the Amphitrite years and the Voyage Report mémoire (taking a data product from prototype to operated service with generative AI under human validation), and personal projects such as Tallyclerk, Clausebound, Clip Factory and the De-margining Artifact.

## Stack

- Rust compiled to WebAssembly
- Leptos 0.7, client-side rendered
- Tailwind CSS v4 plus scoped CSS
- GSAP and ScrollTrigger for motion
- Trunk for local development and static builds

## Content

Most portfolio copy lives in `content.json`. A project row is a link when it has an `href`; its `cta` is the label shown under the title, so the row reads as a link on touch screens too. Leave `href` empty for work with nothing public to open.

PDF links are real links. With a mouse they open in the in-page preview; on touch screens they open the PDF itself, because mobile browsers do not render a PDF inside an iframe.

Static assets live in `public/`:

- `liam-portrait-white.jpg`
- `liam-portrait-black.jpg`
- `CV_SOFT.pdf` (French CV)
- `CV_SOFT_EN.pdf` (English CV)
- `Memoire_Liam_Abourousse.pdf`
- `og-image.jpg`
- `tallyclerk.html`, `tallyclerk/` and `clausebound.html`, `clausebound/`: standalone case study pages

SEO, social preview metadata, copied public files, and the Trunk Rust entry are configured in `index.html`.

## Local Development

```bash
rustup target add wasm32-unknown-unknown
cargo install trunk
npm ci
trunk serve --open --public-url /
```

The existing GitHub Pages workflow builds with:

```bash
trunk build --release --public-url /
```

Production site: https://bardakor.github.io/

If the repository or Pages path changes, update these in the same pass:

- `index.html` canonical, Open Graph URL, Twitter URL, and `data-public-url`
- `.github/workflows/deploy.yml` public URL
- `public/sitemap.xml`
- `public/robots.txt`

## Verification

Useful local checks:

```bash
npm ci
npx @tailwindcss/cli -i styles/input.css -o styles/tailwind-output.css
python3 -m json.tool content.json >/dev/null
trunk build --release --public-url /
```

## License

MIT — see [LICENSE](LICENSE).
