
void FUN_6f11da90(int param_1,int param_2,int param_3,undefined4 param_4,int param_5,
                 undefined4 param_6,undefined4 param_7)

{
  uint *puVar1;
  int iVar2;
  undefined4 uVar3;
  undefined4 *puVar4;
  undefined4 *puVar5;
  int in_ECX;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  
  FUN_6f11bcb0();
  local_14 = DAT_6fbb81d4;
  local_10 = DAT_6fbb81d4;
  puVar4 = (undefined4 *)FUN_6f0528b0(in_ECX + 0x84);
  puVar5 = (undefined4 *)FUN_6f0528b0(in_ECX + 0x80);
  local_1c = *puVar5;
  local_18 = *puVar4;
  FUN_6f10bf30(&local_1c,1);
  uVar3 = DAT_6fbb81d4;
  *(undefined4 *)(in_ECX + 0xc4) = DAT_6fbb81d4;
  *(undefined4 *)(in_ECX + 0xc0) = uVar3;
  if (param_1 != 0) {
    FUN_6f11d6f0(0);
  }
  if (param_5 != 0) {
    FUN_6f11c7d0(*(undefined4 *)(*(int *)(in_ECX + 0xa8) + 0x9c),param_5,param_6,param_7,2);
  }
  if (param_2 != 0) {
    if (param_3 == 0) {
      FUN_6f11d4a0();
    }
    else {
      FUN_6f11d510(param_4);
    }
  }
  if (*(int *)(in_ECX + 0xa8) != 0) {
    local_1c = DAT_6fbc6744;
    local_18 = DAT_6fbc6744;
    FUN_6f1152d0(&local_1c,0);
    iVar2 = *(int *)(in_ECX + 0xa8);
    FUN_6f114f50();
    puVar1 = (uint *)(iVar2 + 0x88);
    *puVar1 = *puVar1 | 0x100000;
  }
  return;
}

