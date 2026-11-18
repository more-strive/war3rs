
void FUN_6f11f9d0(void)

{
  int iVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  int in_ECX;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  int local_8;
  
  if (*(int *)(in_ECX + 0x1c) != 0) {
    FUN_6f11e060();
    if ((*(uint *)(in_ECX + 0x30) & 0x40000) != 0) {
      FUN_6f11e4f0(1,0,0);
    }
    local_8 = FUN_6f11ef20(0);
    if (local_8 != 0) {
      iVar1 = local_8 + 0x80;
      local_14 = 0;
      local_18 = 0;
      puVar2 = (undefined4 *)FUN_6f0528b0(local_8 + 0x84);
      puVar3 = (undefined4 *)FUN_6f0528b0(iVar1);
      local_20 = *puVar3;
      local_1c = *puVar2;
      FUN_6f10bf30(&local_20,1);
    }
    FUN_6f1203a0();
  }
  return;
}

