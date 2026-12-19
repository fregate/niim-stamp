# What we found in /Applications/NIIMBOT 2.app

/Applications/NIIMBOT 2.app starts /Applications/NIIMBOT 2.app/Contents/MacOS/NIIMBOT, so that's what we looked at.

NIIMBOT is a program for Mac, built for arm64 (64-bit). It looks like it was made with Flutter (Dart). Its internal names were removed (stripped), so most functions will have generated names. Its own code is compiled Dart (a Dart AOT snapshot) in /Applications/NIIMBOT 2.app/Contents/MacOS/../Frameworks/App.framework/App, not in this file: analyse that file.

Evidence ev_a5924d79883a55fb4b68cb812610bc4b7084eafd49a4165ec03a57cf6deb2838.

```json
{
  "architecture": "arm64",
  "bits": 64,
  "dotnet_arch": null,
  "entry_point": "0x10004d010",
  "flutter": {
    "confidence": "observed",
    "dart_code": "/Applications/NIIMBOT 2.app/Contents/MacOS/../Frameworks/App.framework/App",
    "evidence": "links the Flutter engine (@rpath/sentry_flutter.framework/Versions/A/sentry_flutter); a Flutter build's files beside the program (../Frameworks/App.framework/App, ../Frameworks/App.framework/Resources/flutter_assets, ../Frameworks/FlutterMacOS.framework)",
    "files": [
      {
        "path": "/Applications/NIIMBOT 2.app/Contents/MacOS/../Frameworks/App.framework/App",
        "role": "dart_code"
      },
      {
        "path": "/Applications/NIIMBOT 2.app/Contents/MacOS/../Frameworks/App.framework/Resources/flutter_assets",
        "role": "assets"
      },
      {
        "path": "/Applications/NIIMBOT 2.app/Contents/MacOS/../Frameworks/FlutterMacOS.framework",
        "role": "engine"
      }
    ]
  },
  "format": "mach-o",
  "format_name": "Mach-O (macOS, iOS)",
  "kind": "executable",
  "libraries": [
    "/usr/lib/libc++.1.dylib",
    "@rpath/libglog.0.dylib",
    "/usr/lib/libiconv.2.dylib",
    "@rpath/libisar.dylib",
    "@rpath/libjcPrinterSdk.dylib",
    "@rpath/libjsoncpp.24.dylib",
    "@rpath/liblego.dylib",
    "@rpath/libniimbot_calamine_excel.dylib",
    "@rpath/libniimbot_canvas_image.dylib",
    "/usr/lib/libz.1.dylib",
    "@rpath/libz.1.dylib",
    "@rpath/AppAuth.framework/Versions/A/AppAuth",
    "/System/Library/Frameworks/AppKit.framework/Versions/C/AppKit",
    "/System/Library/Frameworks/Carbon.framework/Versions/A/Carbon",
    "/System/Library/Frameworks/CoreBluetooth.framework/Versions/A/CoreBluetooth",
    "/System/Library/Frameworks/CoreGraphics.framework/Versions/A/CoreGraphics",
    "/System/Library/Frameworks/CoreText.framework/Versions/A/CoreText",
    "/System/Library/Frameworks/Foundation.framework/Versions/C/Foundation",
    "@rpath/GTMAppAuth.framework/Versions/A/GTMAppAuth",
    "@rpath/GTMSessionFetcher.framework/Versions/A/GTMSessionFetcher",
    "@rpath/GoogleSignIn.framework/Versions/A/GoogleSignIn",
    "/System/Library/Frameworks/LocalAuthentication.framework/Versions/A/LocalAuthentication",
    "/System/Library/Frameworks/Security.framework/Versions/A/Security",
    "@rpath/Sentry.framework/Versions/A/Sentry",
    "@rpath/connectivity_plus.framework/Versions/A/connectivity_plus",
    "@rpath/device_info_plus.framework/Versions/A/device_info_plus",
    "@rpath/file_picker.framework/Versions/A/file_picker",
    "@rpath/file_selector_macos.framework/Versions/A/file_selector_macos",
    "@rpath/irondash_engine_context.framework/Versions/A/irondash_engine_context",
    "@rpath/isar_flutter_libs.framework/Versions/A/isar_flutter_libs",
    "@rpath/layout_forge.framework/Versions/A/layout_forge",
    "@rpath/macos_window_utils.framework/Versions/A/macos_window_utils"
  ],
  "next_steps": [
    {
      "args": {
        "path": "/Applications/NIIMBOT 2.app/Contents/MacOS/../Frameworks/App.framework/App"
      },
      "tool": "apple_macho_show",
      "why": "inspect the Mach-O framework containing the app's compiled Dart code"
    },
    {
      "tool": "core_overview_show",
      "why": "a one-page summary: sections, imports, counts"
    },
    {
      "tool": "native_functions_list",
      "why": "every function we found"
    },
    {
      "tool": "native_strings_find",
      "why": "find text the program shows or uses"
    },
    {
      "tool": "native_function_study",
      "why": "a full dossier on one function (start with main or the entry point)"
    },
    {
      "tool": "core_feature_find",
      "why": "follow a word you see in the app to the code behind it"
    },
    {
      "tool": "apple_objc_classes_list",
      "why": "Objective-C classes and their methods"
    }
  ],
  "operating_system": "Mac",
  "plain_english": "NIIMBOT is a program for Mac, built for arm64 (64-bit). It looks like it was made with Flutter (Dart). Its internal names were removed (stripped), so most functions will have generated names. Its own code is compiled Dart (a Dart AOT snapshot) in /Applications/NIIMBOT 2.app/Contents/MacOS/../Frameworks/App.framework/App, not in this file: analyse that file.",
  "recommended_toolsets": [
    "core",
    "native",
    "apple"
  ],
  "stripped": true,
  "symbol_table_stripped": true,
  "toolchain_hints": [
    {
      "category": "framework",
      "evidence": "links the Flutter engine (@rpath/sentry_flutter.framework/Versions/A/sentry_flutter); a Flutter build's files beside the program (../Frameworks/App.framework/App, ../Frameworks/App.framework/Resources/flutter_assets, ../Frameworks/FlutterMacOS.framework)",
      "id": "flutter",
      "label": "Flutter (Dart)",
      "strength": "strong"
    },
    {
      "category": "language",
      "evidence": "section __swift5_typeref",
      "id": "swift",
      "label": "Swift",
      "strength": "strong"
    },
    {
      "category": "language",
      "evidence": "Objective-C metadata sections",
      "id": "objc",
      "label": "Objective-C",
      "strength": "strong"
    }
  ]
}
```

## Ghidra

Ghidra couldn't analyse /Applications/NIIMBOT 2.app/Contents/MacOS/NIIMBOT (could not start Ghidra: this Ghidra has no decompiler program for this computer, which its public downloads leave out on macOS. Build it once by running `./gradlew buildNatives` in /Users/a/Library/Application Support/craft-anything/engines/ghidra/ghidra_12.2_PUBLIC/support/gradle), so decompiling uses the built-in decompiler.
