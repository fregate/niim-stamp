"""Package the release executable and a portable macOS Quick Action."""
import plistlib, pathlib, shutil, subprocess, tempfile
root=pathlib.Path(__file__).resolve().parent
name="Оттиск — печать из буфера"
stage=tempfile.TemporaryDirectory(dir=root/"target")
bundle=pathlib.Path(stage.name)/"Оттиск.app"
out=bundle/"Contents"/"Resources"
out.mkdir(parents=True,exist_ok=True)
def write(path,content):
    (out/path).write_bytes(plistlib.dumps(content))
write("Service.plist",dict(NSServices=[dict(NSMenuItem={"default":name},NSMessage="runWorkflowAsService",NSRequiredContext={},NSSendTypes=[],NSReturnTypes=[])]))
action_path="/System/Library/Automator/Run Shell Script.action"
with open(action_path+"/Contents/Info.plist","rb") as f:
    spec=plistlib.load(f)
action={key:spec[key] for key in ["AMAccepts","AMProvides","AMApplication","AMName","AMIconName","AMCategory","CFBundleIdentifier","CFBundleVersion"]}
command="""if [ -x '/Applications/Оттиск.app/Contents/MacOS/labeldesk' ]; then
    exec /usr/bin/open -n '/Applications/Оттиск.app' --args --paste
fi
exec /usr/bin/open -n -b local.labeldesk.studio --args --paste"""
action.update(ActionBundlePath=action_path,ActionName=spec["AMName"],BundleIdentifier=spec["CFBundleIdentifier"],ClassName="RunShellScriptAction",isViewVisible=True,
ActionParameters=dict(spec["AMDefaultParameters"],COMMAND_STRING=command,CheckedForUserDefaultShell=True),
InputUUID="9CF64B05-013E-489C-B07A-060E6753F7F1",OutputUUID="92DEDCB9-22F7-4CA4-9450-A00E1B615754",UUID="5B2BED07-C316-4664-92B5-BF845A1AC52F")
meta=dict(workflowTypeIdentifier="com.apple.Automator.servicesMenu",serviceInputTypeIdentifier="com.apple.Automator.nothing",serviceOutputTypeIdentifier="com.apple.Automator.nothing",serviceApplicationBundleID="",serviceApplicationPath="",serviceProcessesInput=False,serviceIconName="NSActionTemplate")
write("Service.wflow",dict(AMApplicationVersion="2.10",AMDocumentVersion="2",AMDocumentType="com.apple.Automator.workflow",actions=[dict(action=action,isViewVisible=True)],connectors={},workflowMetaData=meta))

shutil.copy2(root/"AppIcon.icns",out/"AppIcon.icns")
bin_dir=bundle/"Contents"/"MacOS"
bin_dir.mkdir(parents=True,exist_ok=True)
shutil.copy2(root/"Info.plist",bundle/"Contents"/"Info.plist")
shutil.copy2(root/"target/release/labeldesk",bin_dir/"labeldesk")
subprocess.run(["codesign","--force","--sign","-",str(bundle)],check=True)

subprocess.run(["codesign","--verify","--deep","--strict",str(bundle)],check=True)
destination=root/bundle.name
previous=pathlib.Path(stage.name)/"previous.app"
if destination.exists():
    destination.rename(previous)
try:
    bundle.rename(destination)
except OSError:
    if previous.exists():
        previous.rename(destination)
    raise
stage.cleanup()
