{
  description = "Offline GitHub pull request reviews";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixos-26.05";

  outputs =
    { self, nixpkgs, ... }:
    let
      inherit (nixpkgs) lib;
      eachSystem = lib.genAttrs [
        "aarch64-darwin"
        "aarch64-linux"
        "x86_64-linux"
      ];
      reviewer = system: nixpkgs.legacyPackages.${system}.callPackage ./package.nix { };
    in
    {
      homeManagerModules.default = import ./home-manager.nix self;
      homeModules.default = self.homeManagerModules.default;

      packages = eachSystem (system: {
        default = reviewer system;
        reviewer = reviewer system;
      });
      devShells = eachSystem (
        system:
        let
          pkgs = nixpkgs.legacyPackages.${system};
        in
        {
          default = pkgs.mkShell {
            inputsFrom = [ (reviewer system) ];
            packages = with pkgs; [
              clippy
              gh
              gitMinimal
              nixfmt
              rustfmt
            ];
          };
        }
      );
    };
}
