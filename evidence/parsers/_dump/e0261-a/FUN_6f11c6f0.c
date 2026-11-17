
void FUN_6f11c6f0(void)

{
  undefined4 uVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  int iVar4;
  int in_ECX;
  undefined1 local_24 [8];
  undefined4 local_1c;
  undefined4 local_18;
  undefined1 local_10 [8];
  float local_8;
  
  uVar1 = FUN_6f0527e0(in_ECX + 0x1c);
  FUN_6f0527e0(in_ECX + 0x18);
  FUN_6f0529d0(uVar1);
  if (local_8 != DAT_6fbb81d4) {
    uVar1 = FUN_6f10d790(local_10);
    FUN_6f03ebf0(local_24,uVar1);
    puVar2 = (undefined4 *)FUN_6f0529d0(in_ECX + 0x1c);
    puVar3 = (undefined4 *)FUN_6f0529d0(in_ECX + 0x18);
    local_1c = *puVar3;
    local_18 = *puVar2;
    iVar4 = FUN_6f11b5d0(&local_1c);
    if (iVar4 != 0) {
      FUN_6f03f640(&local_1c,1);
    }
  }
  return;
}

