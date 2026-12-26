self:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.programs.reviewer;
  packages = self.packages.${pkgs.stdenv.hostPlatform.system};
in
{
  options.programs.reviewer = {
    enable = lib.mkEnableOption "Reviewer for offline GitHub pull request reviews";
    package = lib.mkPackageOption packages "reviewer" { pkgsText = "reviewer.packages.\${system}"; };
  };

  config = lib.mkIf cfg.enable {
    home.packages = [ cfg.package ];
  };
}
