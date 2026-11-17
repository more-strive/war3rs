
void FUN_6f3b6b70(int *param_1,float *param_2,float *param_3)

{
  float *pfVar1;
  int iVar2;
  int iVar3;
  int iVar4;
  undefined4 uVar5;
  char *pcVar6;
  undefined *puVar7;
  int *in_ECX;
  undefined4 *puVar8;
  undefined4 uVar9;
  float local_7a8;
  float local_7a4;
  float local_7a0;
  undefined4 local_79c;
  float *local_798;
  int local_794;
  int local_790;
  float local_78c;
  undefined1 local_788 [512];
  undefined1 local_588 [512];
  undefined1 local_388;
  undefined1 local_387 [255];
  undefined1 local_288 [512];
  undefined1 local_88 [64];
  undefined1 local_48 [64];
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  local_798 = param_3;
  if (in_ECX[0x25] == 0) {
    in_ECX[0x24] = 1;
    (**(code **)(*in_ECX + 0x68))();
  }
  local_794 = param_1[0x39];
  local_78c = *param_2;
  local_48[0] = 0;
  local_88[0] = 0;
  local_7a4 = local_78c + *local_798;
  local_790 = param_1[0x38];
  FUN_6f0528b0(&local_78c);
  FUN_6f0529d0(&local_7a4);
  FUN_6f64fbf0();
  puVar8 = &DAT_6fbb8270;
  FUN_6f052af0(&DAT_6fbb81e8);
  pfVar1 = (float *)FUN_6f0527e0(puVar8);
  local_7a0 = *pfVar1;
  if (local_7a0 <= 0.0) {
    iVar2 = FUN_6f7712e0();
    local_78c = (float)-iVar2;
  }
  else {
    local_78c = (float)FUN_6f7712e0();
  }
  if (local_7a8 <= 0.0) {
    iVar2 = FUN_6f7712e0();
    iVar2 = -iVar2;
  }
  else {
    iVar2 = FUN_6f7712e0();
  }
  iVar3 = FUN_6f64cae0();
  local_790 = 0;
  local_79c = 0;
  iVar4 = FUN_6f66a8e0();
  if (iVar4 != 0) {
    (**(code **)(*param_1 + 0xec))();
    local_79c = FUN_6f6ac3c0();
    local_790 = iVar3;
  }
  uVar9 = 0;
  uVar5 = FUN_6f324ad0(0);
  FUN_6f0c11e0(uVar5,uVar9);
  if ((*(byte *)(param_1 + 8) & 8) == 0) {
    Ordinal_578(local_88,0x40,&DAT_6f952fb0,iVar2);
    FUN_6f38c8e0(*param_2 + *local_798);
  }
  else {
    FUN_6f090b00(0x40);
  }
  FUN_6f3baec0();
  iVar2 = local_790;
  if (local_790 != 0) {
    Ordinal_578(local_48,0x40,&DAT_6f952fb0,local_79c);
  }
  FUN_6f3baec0();
  local_288[0] = 0;
  local_788[0] = 0;
  FUN_6f090b00(0x40);
  Ordinal_503(local_48,&DAT_6f965c00,0x40);
  Ordinal_503(local_48,local_88,0x40);
  if ((&PTR_s_ARMOR_SMALL_6fb69ad4)[local_794] != (undefined *)0x0) {
    FUN_6f090b00(0x200);
    Ordinal_503(local_288,local_588,0x200);
    Ordinal_503(local_288,&DAT_6f965c00,0x200);
  }
  Ordinal_503(local_288,&DAT_6f95be10,0x200);
  if ((*(byte *)(param_1 + 8) & 8) == 0) {
    FUN_6f090b00(0x200);
    Ordinal_503(local_288,local_588,0x200);
    Ordinal_503(local_288,&DAT_6f965c00,0x200);
    Ordinal_578(local_788,0x200,&DAT_6f952fb0,local_78c);
    if (local_7a4 != DAT_6fbb81d4) {
      Ordinal_503(local_788,&DAT_6f97a41c,0x200);
    }
    Ordinal_503(local_788,&DAT_6f991d90,0x200);
    if (local_7a4 != DAT_6fbb81d4) {
      pcVar6 = "|CFF00FF00";
      if (local_7a4 <= DAT_6fbb81d4) {
        pcVar6 = "|CFFFF0000";
      }
      Ordinal_503(local_288,pcVar6,0x200);
    }
    Ordinal_503(local_288,local_788,0x200);
  }
  if (param_1[0x7b] != 0) {
    Ordinal_503(local_288,&DAT_6f95be10,0x200);
    FUN_6f090b00(0x200);
    Ordinal_503(local_288,local_588,0x200);
    Ordinal_503(local_288,&DAT_6f965c00,0x200);
    puVar8 = (undefined4 *)FUN_6f5df1e0(&local_78c);
    FUN_6f38d440(*puVar8,local_798[1] + param_2[1]);
  }
  if (iVar2 != 0) {
    Ordinal_503(local_288,&DAT_6f95be10,0x200);
    FUN_6f090b00(0x200);
    Ordinal_503(local_288,local_588,0x200);
    Ordinal_503(local_288,&DAT_6f965c00,0x200);
    FUN_6f38dae0(local_288,0x200);
  }
  local_388 = 0;
  memset(local_387,0,0xff);
  Ordinal_578(&local_388,0x100,"%s_V%d",(&PTR_s_ARMORTIP_SMALL_6fb69af4)[local_794],DAT_6fb592f0);
  puVar7 = &DAT_6f991d54;
  if (in_ECX[0x4e] == 0) {
    puVar7 = &DAT_6f991d58;
  }
  Ordinal_503(&local_388,puVar7,0x100);
  iVar2 = FUN_6f090b00(0x200);
  if (iVar2 == 0) {
    FUN_6f090b00(0x200);
  }
  FUN_6f3b10a0(local_48,local_288,local_788);
  FUN_6f771125();
  return;
}

