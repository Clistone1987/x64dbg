<h1 align="center">X64dbg - Native Binary Debugger and Disassembler for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-44cc11?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-2563eb?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0969da?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-3fb950?style=flat" alt="Release 2026"></p>

<p align="center"><i>X64dbg - x64 debugger, disassembler, breakpoints, plugin scripting</i></p>

<p align="center"><img src="./assets/cover.png" alt="X64dbg on Windows, reference page banner" width="100%"></p>

<h2 align="center">🚀 Open Install Guide</h2>

<p align="center">
  <a href="https://clistone1987.github.io/x64dbg/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About X64dbg

X64dbg is an open-source debugger for Windows that disassembles and debugs native 32-bit and 64-bit executables. It is developed by the X64dbg project and ships as a portable executable bundling x32dbg and x64dbg.
​
## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 7 SP1 | Windows 10/11 64-bit |
| CPU | x86 or x64, 1 GHz | x64, 2 GHz or faster |
| RAM | 1 GB | 4 GB or more |
| Network | Not required for offline debugging | Internet for plugin downloads |
| Storage | 100 MB free | 500 MB free for databases and plugins |
| Debugger build | x32dbg for 32-bit targets | x64dbg for 64-bit targets |

## Recipes

### Recipe 1: Attach to a running process and pause it

Attach to a live executable to inspect its threads and memory.

1. Launch x64dbg and click **File, Attach** (or press Alt+A).
2. Select the target process in the list and confirm with **Attach**.
3. The debugger pauses the process at a system breakpoint; press F9 to continue or F8 to step.
4. Open the **Threads** tab to switch between active thread contexts.
​
**Gotcha:** Attaching to a protected or anti-debug process may crash it; detach cleanly with **File, Detach** instead of terminating.

### Recipe 2: Set software and hardware breakpoints

Break execution at a known address or on memory access.

1. In the **CPU** disassembly view, right-click a line and choose **Breakpoint, Toggle** (F2) for a software breakpoint.
2. For hardware breaks, right-click and pick **Breakpoint, Set Hardware on Execution** or **Hardware on Write**.
3. Open the **Breakpoints** tab to review, enable, or disable entries.
4. Press F9 to run until a breakpoint hits.

**Gotcha:** Software breakpoints patch the code bytes, so checksums or self-modifying code may detect them; use hardware breakpoints on protected targets.

### Recipe 3: Trace a function with step into and step over

Walk through a routine line by line to understand its logic.

1. Pause at the target address using a breakpoint or **Debug, Run to User Code** (Alt+F9).
2. Press F7 to step into a call and F8 to step over it.
3. Watch CPU registers in the right-hand pane after each step.
4. Use **Trace, Trace Into** to log instructions automatically until a condition hits.

**Gotcha:** The trace log fills memory quickly on long runs; set a break condition on the **Trace** dialog before starting.

### Recipe 4: Patch an instruction and save the binary

Modify a conditional jump or immediate in memory, then export the patched file.

1. In the **CPU** view, right-click the instruction and choose **Binary, Edit** (or press Space).
2. Replace the bytes with the desired assembly, then confirm.
3. Right-click the patched line and select **Patches, Patch File**.
4. Save to a new file name and verify with **File, Open** on the copy.

**Gotcha:** Patches apply to the on-disk file only through **Patch File**; re-running the original executable discards memory edits.

### Recipe 5: Run a script to log API calls

Automate breakpoint handling using the built-in scripting engine.

1. Open **File, Scripting, Script Editor** and create a new script.
2. Add commands such as `bp` on an imported API and a `log` line inside the breakpoint handler.
3. Close the editor and run the script via **File, Scripting, Load Script**.
4. Watch output in the **Log** tab while the target executes.

**Gotcha:** Script breakpoints must be set with the script engine callbacks; plain UI breakpoints will not trigger script commands unless a handler is registered.

### Recipe 6: Load a plugin and inspect exports
​
Extend the debugger with a plugin and browse a module's export table.

1. Copy the plugin DLL into the `plugins` folder next to x64dbg.exe and restart the debugger.
2. Confirm it appears under **Plugins** in the menu bar.
3. Open **View, Symbols** and choose the loaded module to list exports.
4. Double-click an export to jump to its address in the CPU view.

**Gotcha:** Plugins must match the debugger bitness; a 32-bit plugin will not load in x64dbg, only in x32dbg.

## FAQ

### How do I switch between x32dbg and x64dbg?

Run x32dbg.exe for 32-bit targets and x64dbg.exe for 64-bit targets. Each ships its own executable and plugins folder inside the same release package.

### Can X64dbg debug a process across a network?

Not natively. X64dbg has no built-in remote debugging server, so remote sessions require a third-party plugin or attaching locally to a process on that machine.
​
### Where are breakpoints and patches stored between sessions?

In a `.dd64` or `.dd32` database file created next to the target executable, plus an optional `.db` backup. Reopening the target restores saved breakpoints and comments.

### Does X64dbg support scripting languages beyond its own engine?

The built-in script engine handles basic automation. Extended scripting with Python or other languages depends on installed plugins that register their own engines.

## Notes

X64dbg is an open-source project maintained by the X64dbg community. Windows and Visual Studio are trademarks of Microsoft Corporation. Plugin and third-party scripting engines are distributed by their respective authors under their own licenses.

<!-- m:db9277c742 -->
