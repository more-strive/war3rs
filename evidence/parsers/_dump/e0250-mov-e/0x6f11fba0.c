
undefined4
FUN_6f11fba0(undefined4 *param_1,undefined4 *param_2,undefined4 *param_3,float *param_4,
            undefined4 param_5)

{
  int iVar1;
  undefined4 uVar2;
  undefined4 *puVar3;
  undefined4 *puVar4;
  undefined4 *puVar5;
  float *pfVar6;
  undefined4 *puVar7;
  int in_ECX;
  undefined4 local_3c;
  undefined4 local_38;
  undefined4 local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined1 local_28 [4];
  undefined1 local_24 [4];
  undefined4 local_20;
  undefined4 local_1c;
  int local_18;
  undefined4 local_14;
  undefined4 local_10;
  float local_c;
  float local_8;
  
  local_18 = in_ECX;
  FUN_6f11f9d0();
  FUN_6f11e4f0(1,0,0);
  *(undefined4 *)(in_ECX + 0x74) = *param_2;
  *(float *)(in_ECX + 0x78) = *param_4;
  local_14 = DAT_6fbc5fb0;
  local_10 = FUN_6f11ef20(1);
  uVar2 = FUN_6f10d790(&local_1c);
  FUN_6f03ebf0(&local_30,uVar2);
  *(undefined4 *)(in_ECX + 0x40) = local_30;
  *(undefined4 *)(in_ECX + 0x44) = local_2c;
  *(undefined4 *)(in_ECX + 0x48) = *param_1;
  *(undefined4 *)(in_ECX + 0x4c) = param_3[2];
  puVar3 = (undefined4 *)FUN_6f0528b0(in_ECX + 0x48);
  puVar7 = param_3 + 1;
  puVar4 = (undefined4 *)FUN_6f0528b0(in_ECX + 0x44);
  puVar5 = (undefined4 *)FUN_6f0528b0((undefined4 *)(in_ECX + 0x40));
  local_3c = *puVar5;
  local_38 = *puVar4;
  local_34 = *puVar3;
  iVar1 = local_18 + 0x50;
  local_8 = DAT_6fbb81d4;
  FUN_6f11ff20(&local_3c,param_2,param_5,local_18 + 0x38,iVar1,&local_8);
  FUN_6f1064a0(local_18);
  FUN_6f0528b0(&DAT_6fbb81d8);
  if (local_c < local_8) {
    local_8 = local_c;
  }
  if (*param_4 <= local_8 && local_8 != *param_4) {
    local_8 = *param_4;
  }
  uVar2 = FUN_6f0527e0(local_18 + 0x54);
  FUN_6f0527e0(iVar1);
  FUN_6f0529d0(uVar2);
  FUN_6f054290();
  *(undefined4 *)(local_18 + 0x58) = param_4;
  puVar3 = (undefined4 *)FUN_6f1b6f70(&param_2,(undefined4 *)(local_18 + 0x58));
  *(undefined4 *)(local_18 + 0x5c) = *puVar3;
  pfVar6 = (float *)FUN_6f0528b0(&DAT_6fbb81d4);
  param_2 = (undefined4 *)ABS(*pfVar6);
  if ((float)param_2 < DAT_6fb59398) {
    local_30 = *param_3;
    local_2c = *puVar7;
    uVar2 = FUN_6f10d790(&param_3);
    FUN_6f03ebf0(local_28,uVar2);
    puVar3 = (undefined4 *)FUN_6f0528b0(local_24);
    puVar7 = (undefined4 *)FUN_6f0528b0(local_28);
    local_20 = *puVar7;
    local_1c = *puVar3;
    FUN_6f10bf00(&local_20,1);
  }
  FUN_6f106520(local_18,local_18 + 0x60,local_18 + 100);
  FUN_6f11dfc0(&local_8,0);
  FUN_6f120320(iVar1);
  FUN_6f11e4f0(0,1,1);
  return 1;
}

