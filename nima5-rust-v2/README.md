# PulseRunner (Rust + WebAssembly)

No local installs required! Build and host this directly on GitHub Pages via GitHub Actions.

## Zero-Install Deploy (Browser Only)

1. Create a new GitHub repo (any name).
2. Unzip and upload everything in this folder (`Add file` -> `Upload files`).
3. Go to **Settings -> Pages -> Source** and select **GitHub Actions**.
4. Wait ~1–2 minutes for the build to finish — your game will go live at:
   `https://<your-username>.github.io/<your-repo>/`

The workflow automatically detects your repo name for `--public-url`, so you don't even have to edit `.github/workflows/deploy.yml`.

## Controls

- **Arrow Keys / WASD**: Steer the orb
- **Spacebar / Click / Tap**: Speed boost
- Collect yellow target orbs to score points and shift colors.
