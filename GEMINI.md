# Project Overview

DevKit Pro is an All-In-One (AIO) Web Utility Suite. It is a single-page web application designed for developers, designers, and power users, containing over 35 different tools. The suite includes utilities for JSON formatting, Base64 encoding/decoding, Markdown previewing, color conversion, hash generation, image manipulation, and more. 

The entire application is self-contained within a single `index.html` file, which includes all necessary HTML, CSS, and JavaScript.

# Building and Running

This project does not require a build step or a local development server. 

*   **To run the application:** Simply open the `index.html` file in any modern web browser.

# Development Conventions

*   **Single-File Architecture:** The project intentionally keeps all logic, styling, and structure within `index.html`. Any new features or styles should be added directly to this file.
*   **Vanilla Technologies:** The application is built using vanilla HTML, CSS, and JavaScript. It does not rely on frontend frameworks (like React, Vue, or Angular) or CSS frameworks (like Tailwind or Bootstrap).
*   **Styling:** Custom CSS is used for styling. The design relies heavily on CSS variables (defined in the `:root` pseudo-class) for consistent theming (e.g., colors, fonts, backgrounds). When adding new UI elements, ensure they utilize these existing variables to maintain the suite's consistent aesthetic.
*   **External Libraries:** While mostly vanilla, the project pulls in a few specific external libraries via CDN (e.g., Google Fonts, qrcode.js, jszip) for specialized functionalities like QR code generation or ZIP file creation.