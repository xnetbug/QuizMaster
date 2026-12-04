# Quizmaster

An offline-first, pen-and-paper quiz host for Windows. Save quizzes as portable ZIP archives that include the quiz and its referenced images, video, and audio. Existing JSON quiz files can still be opened.

## Requirements

Windows 10 or later, Node.js and npm, Rust with the Windows MSVC toolchain, Microsoft C++ Build Tools, and Microsoft Edge WebView2 Runtime. WebView2 is present on most current Windows installations but is not guaranteed on every machine.

## Run and build

```powershell
npm install
npm run tauri dev
npm run tauri build
```

The unbundled executable is `src-tauri/target/release/quizmaster.exe`. It uses the system WebView2 Runtime; a missing runtime must be installed separately. The executable does not need an installer. Build on Windows with the prerequisites above.

## Hosting

Create rounds and questions in Quiz editor, then save the quiz. Add teams and adjust scores in Scoreboard. In Live control, open the audience display and drag it to the projector before toggling fullscreen. Select a round and question, then show the question or reveal its answer. Sorting answers are shuffled when the question is shown; the reveal uses that same letter mapping. The media controls play, pause, restart and adjust the volume of the current question’s audio and video in the display window. You can attach MP4, WebM or OGV video; playback depends on the codecs supported by the installed WebView2 Runtime. Windows may require interaction with the display before allowing audio playback.

Answer sheets can be printed from the Answer sheets tab. Select Microsoft Print to PDF in the print dialog to save a PDF. Player sheets do not include prompts or answers. The host key includes answers.

Save after edits. The ZIP includes all referenced media, including card, background, and Welcome images. Opening a ZIP extracts its media into the app cache. A missing source file prevents saving so the archive is never silently incomplete. Existing JSON quizzes continue to reference their original local media paths until saved as ZIP. Closing the application without saving discards unsaved changes.

## Custom cards and question media

Use Custom cards to create reusable text slides with an optional image. Show a card from the editor or Live control, and use Return to previous view in Live control to resume the previous screen. Cards and their images are included in the saved quiz archive.

For questions with media, select “Play audio or video before showing the question” to play the attached audio and/or video first. Video fills the audience display. Once all media ends, the question appears automatically; use Skip to question if needed. The visibility checkbox independently shows an image or paused video still beside the question. When it is unchecked, visual media is hidden. Older quizzes default to visible media and no automatic playback.

## Matching questions and appearance

Select Match columns in the question editor and enter four correct pairs, one per row. The audience sees the left items numbered 1–4 and the right items shuffled and labelled A–D. The reveal shows the correct number-to-letter matches. Player sheets include four answer spaces; the host key lists the correct pairs and, after the question has been shown, its current letter mapping.

Use Appearance to set the audience background, text, accent and answer-panel colours. Optionally select a local background image and adjust its opacity over the background colour. Appearance settings and the background image are included in the saved quiz archive. Older quizzes use the default colours.

The background image can fill the screen, fit within it, or use a custom width percentage. In Appearance, the Welcome screen can also have its own picture positioned to the left, right, above or below the text. Its background-image toggle affects only the Welcome screen; the background colour remains visible. These settings and their images are included in the saved quiz archive.

Answer markers are circled on the audience display. Use Appearance → Answer circles to choose their colour.
