
void FUN_6f120320(void)

{
  int iVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  undefined4 local_14;
  undefined4 local_10;
  int local_8;
  
  iVar1 = FUN_6f11ef20(0);
  if (iVar1 != 0) {
    local_8 = iVar1;
    FUN_6f10c690(&DAT_6fb59478);
    FUN_6f11f460(&DAT_6fb59478);
    FUN_6f11f480(&DAT_6fb59478);
    puVar2 = (undefined4 *)FUN_6f0528b0(iVar1 + 0x84);
    puVar3 = (undefined4 *)FUN_6f0528b0(iVar1 + 0x80);
    local_14 = *puVar3;
    local_10 = *puVar2;
    FUN_6f10bf30(&local_14,1);
  }
  return;
}

