
void FUN_6f3faf20(int param_1)

{
  int iVar1;
  int iVar2;
  undefined4 uVar3;
  int *in_ECX;
  int iVar4;
  undefined4 uVar5;
  
  iVar1 = param_1;
  iVar2 = FUN_6f3e1ec0(param_1,1,1);
  if (iVar2 != 0) {
    return;
  }
  if ((iVar1 != 0) && (iVar2 = FUN_6f037350(), iVar2 != 0)) {
    iVar4 = 0;
    if (*(int *)(iVar2 + 0xc) == 0x2b61676c) {
      iVar4 = iVar2;
    }
    if (iVar4 != 0) {
      in_ECX[0x5d] = *(int *)(iVar4 + 0x14);
      in_ECX[0x5e] = *(int *)(iVar4 + 0x18);
      goto LAB_6f3faf87;
    }
  }
  in_ECX[0x5e] = -1;
  in_ECX[0x5d] = -1;
LAB_6f3faf87:
  if (in_ECX[0x71] == 0) {
    (**(code **)(*in_ECX + 0x340))(iVar1,1);
  }
  iVar2 = in_ECX[0xc];
  if (iVar2 == 0) {
    iVar2 = FUN_6f038ae0();
  }
  FUN_6f673b30();
  FUN_6f674f80(0xd0185,iVar1,&DAT_6fbb81d4,0);
  FUN_6f674f80(0xd0184,iVar1,&DAT_6fbb81d4,0);
  uVar5 = 0;
  uVar3 = FUN_6f3fa330(&param_1,in_ECX[0x14]);
  FUN_6f674f80(0xd0171,iVar1,uVar3,uVar5);
  FUN_6f675070(5);
  *(uint *)(iVar2 + 0x5c) = *(uint *)(iVar2 + 0x5c) | 2;
  return;
}

