
void FUN_6f693130(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4,
                 undefined4 param_5)

{
  undefined4 *puVar1;
  undefined4 *puVar2;
  char *pcVar3;
  int iVar4;
  int in_ECX;
  int iVar5;
  undefined1 local_11c [12];
  int local_110;
  int local_10c;
  undefined1 local_108 [256];
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  FUN_6f025df0(param_1);
  puVar1 = (undefined4 *)(in_ECX + 0x10);
  *(undefined4 *)(in_ECX + 0x18) = param_2;
  *(undefined4 *)(in_ECX + 0x20) = param_3;
  *puVar1 = param_1;
  puVar2 = (undefined4 *)(in_ECX + 0x30);
  *(undefined4 *)(in_ECX + 0x28) = param_4;
  *puVar2 = param_5;
  FUN_6f689500(puVar1,in_ECX + 0x38,"unitID");
  FUN_6f689500(puVar1,in_ECX + 0x44,"race");
  FUN_6f689500(puVar1,in_ECX + 0x50,"valid");
  FUN_6f689500(puVar1,in_ECX + 0x5c,"deathType");
  FUN_6f689500(puVar1,in_ECX + 0x68,&DAT_6fa4d4f8);
  FUN_6f689500(puVar1,in_ECX + 0x74,"turnRate");
  FUN_6f689500(puVar1,in_ECX + 0x80,"propWin");
  FUN_6f689500(puVar1,in_ECX + 0x8c,"orientInterp");
  FUN_6f689500(puVar1,in_ECX + 0x98,"formation");
  FUN_6f689500(puVar1,in_ECX + 0xa4,"death");
  FUN_6f689500(puVar1,in_ECX + 0xb0,"threat");
  FUN_6f689500(puVar1,in_ECX + 0xbc,"canSleep");
  FUN_6f689500(puVar1,in_ECX + 200,"cargoSize");
  FUN_6f689500(puVar1,in_ECX + 0xd4,"targType");
  FUN_6f689500(puVar1,in_ECX + 0xe0,"movetp");
  FUN_6f689500(puVar1,in_ECX + 0xec,"moveHeight");
  FUN_6f689500(puVar1,in_ECX + 0xf8,"moveFloor");
  FUN_6f689500(puVar1,in_ECX + 0x104,"pathTex");
  FUN_6f689500(puVar1,in_ECX + 0x110,"fatLOS");
  FUN_6f689500(puVar1,in_ECX + 0x11c,"points");
  FUN_6f689500(puVar1,in_ECX + 0x128,&DAT_6fa4e008);
  FUN_6f689500(puVar1,in_ECX + 0x134,"buffType");
  FUN_6f689500(puVar1,in_ECX + 0x140,"buffRadius");
  FUN_6f689500(puVar1,in_ECX + 0x14c,"nameCount");
  FUN_6f689500(puVar1,in_ECX + 0x158,"version");
  FUN_6f689500(puVar1,in_ECX + 0x164,"canFlee");
  FUN_6f689500(puVar1,in_ECX + 0x170,"requireWaterRadius");
  FUN_6f689500(puVar1,in_ECX + 0x17c,"isBuildOn");
  FUN_6f689500(puVar1,in_ECX + 0x188,"canBuildOn");
  FUN_6f689500(puVar2,in_ECX + 0x194,"unitBalanceID");
  FUN_6f689500(puVar2,in_ECX + 0x1a0,"level");
  FUN_6f689500(puVar2,in_ECX + 0x1ac,&DAT_6fa4e080);
  FUN_6f689500(puVar2,in_ECX + 0x1b8,"goldcost");
  FUN_6f689500(puVar2,in_ECX + 0x1c4,"lumbercost");
  FUN_6f689500(puVar2,in_ECX + 0x1d0,"goldRep");
  FUN_6f689500(puVar2,in_ECX + 0x1dc,"lumberRep");
  FUN_6f689500(puVar2,in_ECX + 0x1e8,"fmade");
  FUN_6f689500(puVar2,in_ECX + 500,"fused");
  FUN_6f689500(puVar2,in_ECX + 0x200,"stockMax");
  FUN_6f689500(puVar2,in_ECX + 0x20c,"stockRegen");
  FUN_6f689500(puVar2,in_ECX + 0x218,"stockStart");
  FUN_6f689500(puVar2,in_ECX + 0x224,"bountydice");
  FUN_6f689500(puVar2,in_ECX + 0x230,"bountysides");
  FUN_6f689500(puVar2,in_ECX + 0x23c,"bountyplus");
  FUN_6f689500(puVar2,in_ECX + 0x248,"lumberbountydice");
  FUN_6f689500(puVar2,in_ECX + 0x254,"lumberbountysides");
  FUN_6f689500(puVar2,in_ECX + 0x260,"lumberbountyplus");
  FUN_6f689500(puVar2,in_ECX + 0x26c,&DAT_6fa4af54);
  FUN_6f689500(puVar2,in_ECX + 0x278,"regenHP");
  FUN_6f689500(puVar2,in_ECX + 0x284,"regenType");
  FUN_6f689500(puVar2,in_ECX + 0x290,"manaN");
  FUN_6f689500(puVar2,in_ECX + 0x29c,"mana0");
  FUN_6f689500(puVar2,in_ECX + 0x2a8,"regenMana");
  FUN_6f689500(puVar2,in_ECX + 0x2b4,&DAT_6fa4e118);
  FUN_6f689500(puVar2,in_ECX + 0x2c0,"minSpd");
  FUN_6f689500(puVar2,in_ECX + 0x2cc,"maxSpd");
  FUN_6f689500(puVar2,in_ECX + 0x2d8,&DAT_6fa4af68);
  FUN_6f689500(puVar2,in_ECX + 0x2e4,"defUp");
  FUN_6f689500(puVar2,in_ECX + 0x2f0,"defType");
  FUN_6f689500(puVar2,in_ECX + 0x2fc,"bldtm");
  FUN_6f689500(puVar2,in_ECX + 0x308,"reptm");
  FUN_6f689500(puVar2,in_ECX + 0x314,"sight");
  FUN_6f689500(puVar2,in_ECX + 800,"nsight");
  FUN_6f689500(puVar2,in_ECX + 0x32c,&DAT_6fa4e15c);
  FUN_6f689500(puVar2,in_ECX + 0x338,&DAT_6fa4e160);
  FUN_6f689500(puVar2,in_ECX + 0x344,&DAT_6fa4e164);
  FUN_6f689500(puVar2,in_ECX + 0x350,"STRplus");
  FUN_6f689500(puVar2,in_ECX + 0x35c,"AGIplus");
  FUN_6f689500(puVar2,in_ECX + 0x368,"INTplus");
  FUN_6f689500(puVar2,in_ECX + 0x374,"Primary");
  FUN_6f689500(puVar2,in_ECX + 0x380,"upgrades");
  FUN_6f689500(puVar2,in_ECX + 0x38c,"tilesets");
  FUN_6f689500(puVar2,in_ECX + 0x398,"nbrandom");
  FUN_6f689500(puVar2,in_ECX + 0x3a4,"repulse");
  FUN_6f689500(puVar2,in_ECX + 0x3b0,"repulseParam");
  FUN_6f689500(puVar2,in_ECX + 0x3bc,"repulseGroup");
  FUN_6f689500(puVar2,in_ECX + 0x3c8,"repulsePrio");
  FUN_6f689500(puVar2,in_ECX + 0x3d4,"preventPlace");
  FUN_6f689500(puVar2,in_ECX + 0x3e0,"requirePlace");
  FUN_6f689500(puVar2,in_ECX + 0x3ec,"isbldg");
  FUN_6f689500(puVar2,in_ECX + 0x3f8,"collision");
  iVar4 = in_ECX + 0x18;
  FUN_6f689500(iVar4,in_ECX + 0x404,"unitUIID");
  FUN_6f689500(iVar4,in_ECX + 0x410,"scale");
  FUN_6f689500(iVar4,in_ECX + 0x41c,"scaleBull");
  FUN_6f689500(iVar4,in_ECX + 0x428,"blend");
  FUN_6f689500(iVar4,in_ECX + 0x434,&DAT_6fa4e234);
  FUN_6f689500(iVar4,in_ECX + 0x440,"maxPitch");
  FUN_6f689500(iVar4,in_ECX + 0x44c,"maxRoll");
  FUN_6f689500(iVar4,in_ECX + 0x458,"elevPts");
  FUN_6f689500(iVar4,in_ECX + 0x464,"elevRad");
  FUN_6f689500(iVar4,in_ECX + 0x470,"fogRad");
  FUN_6f689500(iVar4,in_ECX + 0x47c,&DAT_6fa4e254);
  FUN_6f689500(iVar4,in_ECX + 0x488,&DAT_6fa4e25c);
  FUN_6f689500(iVar4,in_ECX + 0x494,"armor");
  FUN_6f689500(iVar4,in_ECX + 0x4a0,&DAT_6f98091c);
  FUN_6f689500(iVar4,in_ECX + 0x4ac,"fileVerFlags");
  FUN_6f689500(iVar4,in_ECX + 0x4b8,"unitSound");
  FUN_6f689500(iVar4,in_ECX + 0x4c4,&DAT_6f98acf8);
  FUN_6f689500(iVar4,in_ECX + 0x4d0,"modelScale");
  FUN_6f689500(iVar4,in_ECX + 0x4dc,&DAT_6fa4e27c);
  FUN_6f689500(iVar4,in_ECX + 0x4e8,"green");
  FUN_6f689500(iVar4,in_ECX + 0x4f4,&DAT_6fa4e288);
  FUN_6f689500(iVar4,in_ECX + 0x500,"uberSplat");
  FUN_6f689500(iVar4,in_ECX + 0x50c,"unitShadow");
  FUN_6f689500(iVar4,in_ECX + 0x518,"buildingShadow");
  FUN_6f689500(iVar4,in_ECX + 0x524,"shadowW");
  FUN_6f689500(iVar4,in_ECX + 0x530,"shadowH");
  FUN_6f689500(iVar4,in_ECX + 0x53c,"shadowX");
  FUN_6f689500(iVar4,in_ECX + 0x548,"shadowY");
  FUN_6f689500(iVar4,in_ECX + 0x554,"shadowOnWater");
  FUN_6f689500(iVar4,in_ECX + 0x560,"selCircOnWater");
  FUN_6f689500(iVar4,in_ECX + 0x56c,&DAT_6fa4d610);
  FUN_6f689500(iVar4,in_ECX + 0x578,"special");
  FUN_6f689500(iVar4,in_ECX + 0x584,"hostilePal");
  FUN_6f689500(iVar4,in_ECX + 0x590,"nbmmIcon");
  FUN_6f689500(iVar4,in_ECX + 0x59c,"hideHeroBar");
  FUN_6f689500(iVar4,in_ECX + 0x5a8,"hideHeroMinimap");
  FUN_6f689500(iVar4,in_ECX + 0x5b4,"hideHeroDeathMsg");
  FUN_6f689500(iVar4,in_ECX + 0x5c0,"hideOnMinimap");
  iVar4 = in_ECX + 0x28;
  FUN_6f689500(iVar4,in_ECX + 0x5cc,"unitWeapID");
  FUN_6f689500(iVar4,in_ECX + 0x5d8,"weapsOn");
  FUN_6f689500(iVar4,in_ECX + 0x5e4,"acquire");
  FUN_6f689500(iVar4,in_ECX + 0x5f0,"minRange");
  FUN_6f689500(iVar4,in_ECX + 0x5fc,"castpt");
  FUN_6f689500(iVar4,in_ECX + 0x608,"castbsw");
  FUN_6f689500(iVar4,in_ECX + 0x614,"launchX");
  FUN_6f689500(iVar4,in_ECX + 0x620,"launchY");
  FUN_6f689500(iVar4,in_ECX + 0x62c,"launchZ");
  FUN_6f689500(iVar4,in_ECX + 0x638,"launchSwimZ");
  FUN_6f689500(iVar4,in_ECX + 0x644,"impactZ");
  FUN_6f689500(iVar4,in_ECX + 0x650,"impactSwimZ");
  local_10c = in_ECX + 0x65c;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"weapType",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x674;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"weapTp",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x68c;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"targs",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x6a4;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"splashTargs",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x6bc;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"atkType",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x6d4;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"rangeN",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x6ec;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,&DAT_6fa4e3ec,iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x704;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"dmgpt",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x71c;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"backSw",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x734;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"RngBuff",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x74c;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,&DAT_6fa4e40c,iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x764;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"sides",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x77c;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"dmgplus",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x794;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"dmgUp",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x7ac;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"Farea",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x7c4;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"Harea",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x7dc;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"Qarea",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x7f4;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"Hfact",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x80c;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"Qfact",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x824;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"targCount",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x83c;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"damageLoss",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x854;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"spillDist",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x86c;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"spillRadius",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x884;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"mindmg",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x89c;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"maxdmg",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  local_10c = in_ECX + 0x8b4;
  iVar5 = 0;
  do {
    iVar5 = iVar5 + 1;
    Ordinal_578(local_108,0x100,&DAT_6f986290,"showUI",iVar5);
    FUN_6f689500(iVar4,local_10c,local_108);
    local_10c = local_10c + 0xc;
  } while (iVar5 < 2);
  iVar4 = in_ECX + 0x20;
  FUN_6f689500(iVar4,in_ECX + 0x8cc,"unitAbilID");
  FUN_6f689500(iVar4,in_ECX + 0x8d8,&DAT_6fa4e4a8);
  FUN_6f689500(iVar4,in_ECX + 0x8e4,"abilList");
  FUN_6f689500(iVar4,in_ECX + 0x8f0,"heroAbilList");
  local_110 = FUN_6f691040(0);
  local_10c = 0;
  if (0 < local_110) {
    do {
      FUN_6f690f00(local_11c,local_10c,0);
      pcVar3 = (char *)FUN_6f6963f0(local_11c);
      FUN_6f698360(local_11c);
      if ((pcVar3 != (char *)0x0) && (*pcVar3 != '\0')) {
        iVar4 = Ordinal_508(pcVar3,&DAT_6f962b8c,0x7fffffff);
        if (iVar4 != 0) {
          FUN_6f335730(0,0);
        }
      }
      FUN_6f68b500(local_11c);
      local_10c = local_10c + 1;
    } while (local_10c < local_110);
  }
  FUN_6f771125();
  return;
}

