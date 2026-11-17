
void FUN_6f120130(undefined4 *param_1)

{
  int iVar1;
  int iVar2;
  undefined8 *puVar3;
  undefined4 *puVar4;
  undefined4 *puVar5;
  undefined4 *puVar6;
  undefined4 uVar7;
  float *pfVar8;
  int *piVar9;
  int in_ECX;
  undefined4 local_48;
  undefined4 local_44;
  undefined4 local_40;
  undefined4 local_3c;
  undefined4 local_38;
  undefined4 local_34;
  undefined1 local_30 [8];
  undefined4 local_28;
  undefined4 *local_24;
  undefined1 local_20 [4];
  undefined1 local_1c [4];
  float local_18;
  undefined4 local_14;
  int local_10;
  float local_c;
  float local_8;
  
  local_10 = in_ECX;
  puVar3 = (undefined8 *)FUN_6f120080(local_20,&DAT_6fbb81d4);
  *(undefined8 *)(in_ECX + 0x40) = *puVar3;
  *(undefined4 *)(in_ECX + 0x48) = *(undefined4 *)(puVar3 + 1);
  local_3c = *param_1;
  local_24 = param_1 + 1;
  local_38 = *local_24;
  local_34 = *(undefined4 *)(in_ECX + 0x4c);
  puVar4 = (undefined4 *)FUN_6f0528b0(in_ECX + 0x48);
  puVar5 = (undefined4 *)FUN_6f0528b0(in_ECX + 0x44);
  puVar6 = (undefined4 *)FUN_6f0528b0((undefined8 *)(in_ECX + 0x40));
  iVar2 = local_10;
  local_48 = *puVar6;
  local_44 = *puVar5;
  local_40 = *puVar4;
  iVar1 = local_10 + 0x50;
  local_8 = DAT_6fbb81d4;
  FUN_6f11ff20(&local_48,local_10 + 0x74,&DAT_6fbb81d4,local_10 + 0x38,iVar1,&local_8);
  local_28 = DAT_6fbc5fb0;
  FUN_6f1064a0(iVar2);
  FUN_6f0528b0(&DAT_6fbb81d8);
  if (local_c < local_8) {
    local_8 = local_c;
  }
  if (*(float *)(iVar2 + 0x78) <= local_8 && local_8 != *(float *)(iVar2 + 0x78)) {
    local_8 = *(float *)(iVar2 + 0x78);
  }
  uVar7 = FUN_6f0527e0(iVar2 + 0x54);
  FUN_6f0527e0(iVar1);
  FUN_6f0529d0(uVar7);
  FUN_6f054290();
  *(float *)(iVar2 + 0x58) = local_18;
  puVar4 = (undefined4 *)FUN_6f1b6f70(local_30,(float *)(iVar2 + 0x58));
  *(undefined4 *)(iVar2 + 0x5c) = *puVar4;
  pfVar8 = (float *)FUN_6f0528b0(&DAT_6fbb81d4);
  local_18 = ABS(*pfVar8);
  if (local_18 < DAT_6fb59398) {
    FUN_6f11ef20(1);
    uVar7 = FUN_6f10d790(local_30);
    FUN_6f03ebf0(local_1c,uVar7);
    piVar9 = (int *)FUN_6f0528b0(&local_18);
    puVar4 = (undefined4 *)FUN_6f0528b0(local_1c);
    local_14 = *puVar4;
    local_10 = *piVar9;
    FUN_6f10bf00(&local_14,1);
  }
  FUN_6f106520(iVar2,iVar2 + 0x60,iVar2 + 100);
  FUN_6f11dfc0(&local_8,0);
  return;
}

