$repos = @(
    @{ Name = "zed"; Git = "https://github.com/zed-industries/zed.git"; Rev = "b45534afa644055160a4ee60ee08fa4e2f5a3445" },
    @{ Name = "gpui-component"; Git = "https://github.com/longbridge/gpui-component.git"; Rev = "311c7e0d104d817ed1ac9a1c7542d508df32f7cf" }
)

foreach ($repo in $repos) {
    if (-not (Test-Path "remote")) {
        New-Item -ItemType Directory -Path "remote" -Force
    }
    Push-Location "remote"
    if (-not (Test-Path $repo.Name)) {
        New-Item -ItemType Directory -Path $repo.Name -Force
    }
    Push-Location $repo.Name
    $rev = (git rev-parse HEAD 2>$null)
    if ($rev -ne $repo.Rev) {
        Remove-Item -Path * -Recurse -Force -ErrorAction SilentlyContinue
        git init
        git remote add origin $repo.Git
        git fetch --depth 1 origin $repo.Rev
        git checkout FETCH_HEAD
    }
    Pop-Location
    Pop-Location
}

Copy-Item -Path "override/*" -Destination "remote" -Recurse -Force