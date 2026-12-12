using UnrealBuildTool;

/// <summary>专用服务器；需要包含 Server 构建支持的 UE 安装或源码引擎。</summary>
public class RurealExampleServerTarget : TargetRules
{
	public RurealExampleServerTarget(TargetInfo target) : base(target)
	{
		Type = TargetType.Server;
		DefaultBuildSettings = BuildSettingsVersion.V7;
		IncludeOrderVersion = EngineIncludeOrderVersion.Unreal5_8;
		ExtraModuleNames.Add("RurealExample");
	}
}
