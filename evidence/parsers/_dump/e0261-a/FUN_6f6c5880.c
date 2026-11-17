
void FUN_6f6c5880(undefined4 param_1,undefined4 param_2)

{
  int iVar1;
  uint uVar2;
  undefined4 uVar3;
  int in_ECX;
  undefined4 *puVar4;
  uint uVar5;
  
  uVar5 = *(int *)(in_ECX + 0x18c) + 1;
  if (*(uint *)(in_ECX + 0x188) < uVar5) {
    uVar2 = *(uint *)(in_ECX + 0x194);
    if (uVar2 == 0) {
      uVar2 = FUN_6f6c6e90(uVar5);
    }
    if (uVar5 % uVar2 != 0) {
      uVar5 = uVar5 + (uVar2 - uVar5 % uVar2);
    }
    FUN_6f6e0650(uVar5);
  }
  iVar1 = *(int *)(in_ECX + 0x18c);
  *(int *)(in_ECX + 0x18c) = iVar1 + 1;
  puVar4 = (undefined4 *)(iVar1 * 0x6c + *(int *)(in_ECX + 400));
  uVar3 = FUN_6f6ce7d0(param_1,param_2);
  *puVar4 = uVar3;
  puVar4[1] = param_2;
  Ordinal_501(puVar4 + 2,param_1,100);
  return;
}

