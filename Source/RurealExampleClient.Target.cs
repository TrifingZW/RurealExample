using UnrealBuildTool;

/// <summary>独立客户端；使用项目的运行时模块，不复用 Game 的目标身份或收据。</summary>
public class RurealExampleClientTarget : TargetRules
{
	public RurealExampleClientTarget(TargetInfo target) : base(target)
	{
		Type = TargetType.Client;
		DefaultBuildSettings = BuildSettingsVersion.V7;
		IncludeOrderVersion = EngineIncludeOrderVersion.Unreal5_8;
		ExtraModuleNames.Add("RurealExample");
	}
}
